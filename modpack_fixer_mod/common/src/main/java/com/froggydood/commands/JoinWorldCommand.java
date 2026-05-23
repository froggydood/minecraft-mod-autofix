package com.froggydood.commands;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.TitleScreen;
import org.jetbrains.annotations.Nullable;

public class JoinWorldCommand implements Command {
    private String name;

    public JoinWorldCommand(String name) { this.name = name; }

    public static CommandParser getParser() { return new JoinWorldCommandParser(); }

    @Override
    public void run() throws Exception {
        Minecraft mc = Minecraft.getInstance();
        mc.createWorldOpenFlows().openWorld(this.name, () -> mc.setScreen(new TitleScreen()));
    }

    private static class JoinWorldCommandParser implements CommandParser {
        @Override
        public @Nullable Command parse(String command, CommandArgs args) throws Exception {
            if (!command.equals("JOIN_WORLD")) {
                return null;
            }
            String name = args.getRequired("name");
            args.assertDidConsumeAll();
            return new JoinWorldCommand(name);
        }
    }
}
