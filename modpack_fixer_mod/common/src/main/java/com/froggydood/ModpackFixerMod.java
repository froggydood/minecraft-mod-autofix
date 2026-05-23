package com.froggydood;

import com.froggydood.commands.CommandServer;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class ModpackFixerMod {
    public static final String MOD_ID = "modpack_fixer";

    public static Logger LOGGER = LoggerFactory.getLogger(MOD_ID);

    public static void init() {
        LOGGER.info("Initializing modpack fixer mod");
        CommandServer.init();
    }
}
