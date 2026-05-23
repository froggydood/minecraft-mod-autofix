package com.froggydood.commands;

import com.froggydood.ModpackFixerMod;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.world.Difficulty;
import net.minecraft.world.level.GameRules;
import net.minecraft.world.level.GameType;
import net.minecraft.world.level.LevelSettings;
import net.minecraft.world.level.WorldDataConfiguration;
import net.minecraft.world.level.levelgen.WorldOptions;
import net.minecraft.world.level.levelgen.presets.WorldPresets;

import java.util.HashMap;

public class CreateWorldCommand implements Command {
    private String name = "AUTO CREATED WORLD";
    private GameType gameType = GameType.CREATIVE;
    private Difficulty difficulty = Difficulty.EASY;
    private boolean hardcore = false;
    private boolean allowCommands = true;
    private long seed = 0;

    public static CommandParser getParser() {
        return new CreateWorldCommandParser();
    }

    public void run() throws Exception {
        Minecraft mc = Minecraft.getInstance();
        if (!(mc.screen instanceof TitleScreen)) {
            throw new Exception("CREATE_WORLD must be called when on title screen");
        }

        ModpackFixerMod.LOGGER.info("Creating new world");

        LevelSettings levelSettings = new LevelSettings(
            this.name,
            this.gameType,
            this.hardcore,
            this.difficulty,
            this.allowCommands,
            new GameRules(),
            WorldDataConfiguration.DEFAULT
        );

        WorldOptions worldOptions = new WorldOptions(this.seed, true, false);

        mc.createWorldOpenFlows().createFreshLevel(
                this.name,
                levelSettings,
                worldOptions,
                WorldPresets::createNormalWorldDimensions,
                mc.screen
        );
        ModpackFixerMod.LOGGER.info("Created new world");
    }

    private static class CreateWorldCommandParser implements CommandParser {
        @Override
        public CreateWorldCommand parse(String cmd, CommandArgs args) throws Exception {
            if (!cmd.equals("CREATE_WORLD")) {
                return null;
            }

            CreateWorldCommand command = new CreateWorldCommand();
            String difficulty = args.get("difficulty");
            if (difficulty != null) {
                switch (difficulty) {
                    case "peaceful":
                        command.difficulty = Difficulty.PEACEFUL;
                        break;
                    case "easy":
                        command.difficulty = Difficulty.EASY;
                        break;
                    case "normal":
                        command.difficulty = Difficulty.NORMAL;
                        break;
                    case "hard":
                        command.difficulty = Difficulty.HARD;
                        break;
                    default:
                        throw new Exception("Argument difficulty must be one of: peaceful, easy, normal, hard");
                }
            }

            String name = args.get("name");
            if (name != null) {
                command.name = name;
            }

            String gameType = args.get("gameType");
            if (gameType != null) {
                switch (gameType) {
                    case "spectator":
                        command.gameType = GameType.SPECTATOR;
                        break;
                    case "survival":
                        command.gameType = GameType.SURVIVAL;
                        break;
                    case "creative":
                        command.gameType = GameType.CREATIVE;
                        break;
                    case "adventure":
                        command.gameType = GameType.ADVENTURE;
                        break;
                    default:
                        throw new Exception("Argument gameType must be one of: spectator, survival, creative, adventure");
                }
            }

            String hardcore = args.get("hardcore");
            if (hardcore != null) {
                switch (hardcore) {
                    case "true":
                        command.hardcore = true;
                        break;
                    case "false":
                        command.hardcore = false;
                        break;
                    default:
                        throw new Exception("Argument hardcore must be one of: true, false");
                }
            }

            String allowCommands = args.get("allowCommands");
            if (allowCommands != null) {
                switch (allowCommands) {
                    case "true":
                        command.allowCommands = true;
                        break;
                    case "false":
                        command.allowCommands = false;
                        break;
                    default:
                        throw new Exception("Argument allowCommands must be one of: true, false");
                }
            }

            String seed = args.get("seed");
            if (seed != null) {
                Number seedNum = Integer.parseInt(seed);
                command.seed = seedNum.longValue();
            }

            args.assertDidConsumeAll();
            return command;
        }
    }

}
