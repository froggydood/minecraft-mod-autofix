package com.froggydood.commands;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.ReceivingLevelScreen;
import net.minecraft.client.gui.screens.TitleScreen;

import java.util.HashMap;

public class LeaveWorldCommand implements Command {
    public static CommandParser getParser() { return new LeaveWorldCommandParser(); }

    @Override
    public void run() throws Exception {
        Minecraft mc = Minecraft.getInstance();
        if (mc.level == null) {
            throw new Exception("User isn't in world");
        }
        mc.level.disconnect();
        mc.setLevel(null, ReceivingLevelScreen.Reason.OTHER);
        mc.setScreen(new TitleScreen());
    }

    private static class LeaveWorldCommandParser implements CommandParser {
        @Override
        public Command parse(String cmd, CommandArgs args) throws Exception {
            if (!cmd.equals("LEAVE_WORLD")) {
                return null;
            }
            args.assertDidConsumeAll();
            return new LeaveWorldCommand();
        }
    }
}