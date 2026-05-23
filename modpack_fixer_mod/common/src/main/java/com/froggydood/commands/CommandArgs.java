package com.froggydood.commands;

import com.froggydood.ModpackFixerMod;
import org.jetbrains.annotations.Nullable;

import java.util.*;

public class CommandArgs {
    private final HashMap<String, String> args;
    private final HashSet<String> usedKeys;

    public CommandArgs(HashMap<String, String> args) {
        this.args = args;
        this.usedKeys = new HashSet<String>();
    }

    public static CommandArgs parse(String str) throws Exception {
        if (str.isEmpty()) return new CommandArgs(new HashMap<String, String>());
        HashMap<String, String> args = new HashMap<String, String>();

        StringBuilder currentKey = new StringBuilder();
        StringBuilder currentVal = new StringBuilder();
        boolean inKey = true;
        boolean inQuotedValue = false;


        int i = -1;
        char[] charArr = str.toCharArray();

        for (char c : charArr) {
            Character prevChar = i >= 0 ? charArr[i] : null;
            i++;
            if (c == '\\') {
                continue;
            }
            if (c == '=' && inKey) {
                inKey = false;
                continue;
            }
            if (c == ' ') {
                if (inKey) throw new Exception("Command syntax error space found, key expected");
                if (!inQuotedValue) {
                    args.put(currentKey.toString(), currentVal.toString());
                    inKey = true;
                    currentKey = new StringBuilder();
                    currentVal = new StringBuilder();
                    continue;
                }
            }
            if (c == '"') {
                if (inKey) throw new Exception("Command syntax error '\"' found, key expected");
                if (prevChar == null || !prevChar.equals('\\')) {
                    inQuotedValue = !inQuotedValue;
                    continue;
                }
            }
            if (inKey) currentKey.append(c);
            else currentVal.append(c);
        }
        args.put(currentKey.toString(), currentVal.toString());

        return new CommandArgs(args);
    }

    public @Nullable String get(String name) {
        this.usedKeys.add(name);
        return this.args.get(name);
    }

    public String toString() {
        return this.args.toString();
    }

    public String getRequired(String name) throws Exception {
        String arg = this.get(name);
        if (arg == null) {
            throw new Exception("Argument '" + name + "' is required");
        }
        return arg;
    }

    private List<String> getUnusedArgs() {
        ArrayList<String> unusedArgs = new ArrayList<String>();
        for (String key : this.args.keySet()) {
            if (!this.usedKeys.contains(key)) {
                unusedArgs.add(key);
            }
        }
        return unusedArgs;
    }

    public void assertDidConsumeAll() throws Exception {
        List<String> unusedArgs = this.getUnusedArgs();
        if (!unusedArgs.isEmpty()) {
            StringBuilder error = new StringBuilder();
            error.append("Unknown arguments: ");
            int i = 0;
            for (String arg : unusedArgs) {
                if (i > 0) error.append(", ");
                error.append(arg);
                i++;
            }

            throw new Exception(error.toString());
        }
    }
}
