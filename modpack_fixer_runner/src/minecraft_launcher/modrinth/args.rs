use std::{
    collections::HashMap,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::Command,
};

use serde::Deserialize;

use crate::util::Memory;

#[derive(Debug, Deserialize)]
struct VersionManifest {
    id: String,
    #[serde(rename = "mainClass")]
    main_class: String,
    arguments: Option<Arguments>,
    #[serde(rename = "minecraftArguments")]
    minecraft_arguments: Option<String>,
    libraries: Vec<Library>,

    #[serde(rename = "inheritsFrom")]
    inherits_from: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Arguments {
    game: Vec<serde_json::Value>,
    jvm: Vec<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct Library {
    name: Option<String>,
    downloads: Option<LibraryDownloads>,
    rules: Option<Vec<serde_json::Value>>,

    #[serde(default)]
    include_in_classpath: bool,
}

#[derive(Debug, Deserialize)]
struct LibraryDownloads {
    artifact: Option<LibraryArtifact>,
}

#[derive(Debug, Deserialize)]
struct LibraryArtifact {
    path: Option<String>,
    url: Option<String>,
}

fn is_jar(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e == "jar")
        .unwrap_or(false)
}

fn lib_key(name: &str) -> Option<String> {
    // "org.ow2.asm:asm-analysis:9.8" -> "org.ow2.asm:asm-analysis"
    let mut parts = name.split(':');
    let group = parts.next()?;
    let artifact = parts.next()?;
    Some(format!("{group}:{artifact}"))
}

fn merge_libraries(parent: Vec<Library>, child: Vec<Library>) -> Vec<Library> {
    let mut map: HashMap<String, Library> = HashMap::new();

    for lib in parent.into_iter().chain(child.into_iter()) {
        let Some(name) = &lib.name else { continue };
        let Some(key) = lib_key(name) else { continue };

        // child overrides parent automatically because it comes later
        map.insert(key, lib);
    }

    map.into_values().collect()
}

fn collect_libraries(
    minecraft_dir: &Path,
    manifest: &VersionManifest,
) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut classpath = Vec::new();
    let mut modulepath = Vec::new();

    // optional dedupe per bucket
    let mut seen_cp = std::collections::HashSet::new();
    let mut seen_mp = std::collections::HashSet::new();

    for lib in &manifest.libraries {
        let Some(downloads) = &lib.downloads else {
            continue;
        };
        let Some(artifact) = &downloads.artifact else {
            continue;
        };

        let path = if let Some(path) = &artifact.path {
            minecraft_dir.join("libraries").join(path)
        } else if let Some(url) = &artifact.url {
            let file_name = url.split('/').last().unwrap_or("unknown.jar");
            let target = minecraft_dir
                .join("libraries")
                .join("_remote")
                .join(file_name);
            let _ = ensure_download(url, &target);
            target
        } else {
            continue;
        };

        if !is_jar(&path) {
            continue;
        }

        let is_cp = lib.include_in_classpath;

        if is_cp {
            if seen_cp.insert(path.clone()) {
                classpath.push(path);
            }
        } else {
            if seen_mp.insert(path.clone()) {
                modulepath.push(path);
            }
        }
    }

    (classpath, modulepath)
}

fn ensure_download(url: &str, target: &Path) -> std::io::Result<()> {
    if target.exists() {
        return Ok(());
    }

    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let bytes = reqwest::blocking::get(url).unwrap().bytes().unwrap();

    std::fs::write(target, &bytes)?;

    Ok(())
}

fn extract_args(values: &[serde_json::Value]) -> Vec<String> {
    let mut result = Vec::new();

    let mut os_str = std::env::consts::OS;
    if os_str == "macos" {
        os_str = "osx"
    }

    let arch_str = std::env::consts::ARCH;

    'outer: for value in values {
        match value {
            serde_json::Value::String(s) => {
                result.push(s.clone());
            }

            serde_json::Value::Object(map) => {
                if let Some(Some(rules)) = map.get("rules").map(|rules| rules.as_array()) {
                    for rule in rules {
                        let Some(rule) = rule.as_object() else {
                            continue 'outer;
                        };
                        if let Some(Some(os)) = rule.get("os").map(|os| os.as_object()) {
                            if let Some(Some(name)) = os.get("name").map(|os| os.as_str()) {
                                if name != os_str {
                                    continue 'outer;
                                }
                            }
                            if let Some(Some(arch)) = os.get("arch").map(|arch| arch.as_str()) {
                                if arch != arch_str {
                                    continue 'outer;
                                }
                            }
                        }
                    }
                }

                if let Some(val) = map.get("value") {
                    match val {
                        serde_json::Value::String(s) => {
                            result.push(s.clone());
                        }

                        serde_json::Value::Array(arr) => {
                            for item in arr {
                                if let Some(s) = item.as_str() {
                                    result.push(s.to_string());
                                }
                            }
                        }

                        _ => {}
                    }
                }
            }

            _ => {}
        }
    }

    result
}

fn load_version(
    minecraft_dir: &Path,
    version: &str,
) -> Result<VersionManifest, Box<dyn std::error::Error>> {
    let path = minecraft_dir
        .join("versions")
        .join(version)
        .join(format!("{version}.json"));

    let text = fs::read_to_string(path)?;
    let manifest: VersionManifest = serde_json::from_str(&text)?;

    if let Some(parent) = &manifest.inherits_from {
        let mut parent_manifest = load_version(minecraft_dir, parent)?;

        parent_manifest.libraries = merge_libraries(parent_manifest.libraries, manifest.libraries);

        // child overrides main class
        parent_manifest.main_class = manifest.main_class;

        // child overrides args if present
        if manifest.arguments.is_some() {
            parent_manifest.arguments = manifest.arguments;
        }

        parent_manifest.minecraft_arguments = manifest.minecraft_arguments;

        return Ok(parent_manifest);
    }

    Ok(manifest)
}

pub fn launch_minecraft(
    minecraft_dir: &PathBuf,
    instance_dir: &PathBuf,
    java_path: &PathBuf,
    minecraft_version: String,
    max_memory: Memory,
) -> Result<(), Box<dyn std::error::Error>> {
    // ------------------------------------------------------------
    // LOAD VERSION JSON
    // ------------------------------------------------------------

    let versions_folder_path = minecraft_dir.join("versions");

    let version_json = versions_folder_path
        .join(&minecraft_version)
        .join(format!("{minecraft_version}.json"));

    let json_text = fs::read_to_string(&version_json).map_err(|err| {
        if err.kind() == ErrorKind::NotFound {
            let res = std::fs::read_dir(versions_folder_path);
            return match res {
                Err(_) => err.to_string(),
                Ok(data) => {
                    let mut error_str = String::from("Version '");
                    error_str.push_str(&minecraft_version);
                    error_str.push_str("' not found. Available versions: ");

                    data.filter_map(|item_res| {
                        let Ok(item) = item_res else { return None };
                        let name_res = item.file_name().into_string();
                        let Ok(name) = name_res else { return None };
                        return Some(name);
                    })
                    .enumerate()
                    .for_each(|(i, name)| {
                        if i > 0 {
                            error_str.push_str(", ")
                        }
                        error_str.push_str(&name);
                    });

                    error_str
                }
            };
        } else {
            return err.to_string();
        }
    })?;

    let manifest: VersionManifest = load_version(minecraft_dir, &minecraft_version)?;

    // ------------------------------------------------------------
    // BUILD CLASSPATH
    // ------------------------------------------------------------

    let (mut classpath_entries, mut modulepath_entries) =
        collect_libraries(minecraft_dir, &manifest);

    let client_jar = minecraft_dir
        .join("versions")
        .join(&minecraft_version)
        .join(format!("{minecraft_version}.jar"));

    classpath_entries.push(client_jar);

    let separator = if cfg!(windows) { ";" } else { ":" };
    let modulepath = modulepath_entries
        .iter()
        .map(|p| p.to_string_lossy())
        .collect::<Vec<_>>()
        .join(separator);

    let classpath = classpath_entries
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join(separator);

    // ------------------------------------------------------------
    // JVM ARGS
    // ------------------------------------------------------------

    let mut jvm_args = vec![
        max_memory.to_max_jvm_string(),
        format!(
            "-Djava.library.path={}",
            instance_dir.join("natives").display()
        ),
        // "-cp".to_string(),
        // classpath,
    ];

    if let Some(arguments) = &manifest.arguments {
        jvm_args.extend(extract_args(&arguments.jvm));
    }
    jvm_args.push("-p".to_string());
    jvm_args.push(modulepath);

    // ------------------------------------------------------------
    // GAME ARGS
    // ------------------------------------------------------------

    let mut game_args = Vec::<String>::new();

    if let Some(arguments) = &manifest.arguments {
        game_args.extend(extract_args(&arguments.game));
    } else if let Some(old_args) = &manifest.minecraft_arguments {
        game_args.extend(old_args.split_whitespace().map(|s| s.to_string()));
    }

    let assets_dir = minecraft_dir.join("assets");
    let libraries_dir = minecraft_dir.join("libraries");
    let natives_dir = minecraft_dir.join("natives");

    let separator = if cfg!(windows) { ";" } else { ":" };

    // Replace variables
    let replacements = [
        ("${auth_player_name}", "Player"),
        ("${version_name}", &minecraft_version),
        ("${game_directory}", instance_dir.to_str().unwrap()),
        ("${assets_root}", assets_dir.to_str().unwrap()),
        ("${assets_index_name}", &minecraft_version),
        ("${auth_uuid}", "00000000-0000-0000-0000-000000000000"),
        ("${auth_access_token}", "offline"),
        ("${user_type}", "legacy"),
        ("${version_type}", "release"),
        ("${classpath}", &classpath),
        ("${classpath_separator}", separator),
        ("${library_directory}", libraries_dir.to_str().unwrap()),
        ("${natives_directory}", natives_dir.to_str().unwrap()),
    ];

    for arg in &mut game_args {
        for (from, to) in &replacements {
            *arg = arg.replace(from, to);
        }
    }

    for arg in &mut jvm_args {
        for (from, to) in &replacements {
            *arg = arg.replace(from, to);
        }
    }

    // ------------------------------------------------------------
    // LAUNCH
    // ------------------------------------------------------------

    let mut cmd = Command::new(java_path);

    cmd.args(&jvm_args);
    cmd.arg(&manifest.main_class);
    cmd.args(&game_args);

    println!("Launching Minecraft...");
    println!("{}", manifest.main_class);
    println!("{:#?}", cmd);

    let mut child = cmd.spawn()?;

    child.wait()?;

    Ok(())
}
