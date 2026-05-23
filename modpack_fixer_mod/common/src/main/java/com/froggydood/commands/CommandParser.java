package com.froggydood.commands;

import org.jetbrains.annotations.Nullable;

import java.util.HashMap;

public interface CommandParser {
    @Nullable Command parse(String command, CommandArgs args) throws Exception;
}
