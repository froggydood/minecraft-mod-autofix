package com.froggydood.commands;

import net.minecraft.client.Minecraft;
import org.jetbrains.annotations.Nullable;

public class GameCommandCommand implements Command {
    private final String command;

    public GameCommandCommand(String command) {
        this.command = command;
    }

    public static CommandParser getParser() { return new GameCommandCommandParser(); }

    @Override
    public void run() throws Exception {
        Minecraft mc = Minecraft.getInstance();
        if (mc.player == null) {
            throw new Exception("User must be in a world to execute a command");
        }
        mc.player.connection.sendCommand(this.command);
    }

    private static class GameCommandCommandParser implements CommandParser {
        @Override
        public @Nullable Command parse(String command, CommandArgs args) throws Exception {
            if (!command.equals("GAME_COMMAND")) {
                return null;
            }
            String gameCommand = args.getRequired("command");
            args.assertDidConsumeAll();
            return new GameCommandCommand(gameCommand);
        }
    }
}
