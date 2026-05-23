package com.froggydood.commands;

import com.froggydood.ModpackFixerMod;
import net.minecraft.client.Minecraft;

import java.io.*;
import java.net.ServerSocket;
import java.net.Socket;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class CommandServer {
    public static final List<CommandParser> commandParsers = List.of(
        CreateWorldCommand.getParser(),
        JoinWorldCommand.getParser(),
        LeaveWorldCommand.getParser(),
        GameCommandCommand.getParser()
    );

    public static void init() {
        final ExecutorService clientProcessingPool = Executors.newFixedThreadPool(10);

        Runnable serverTask = new Runnable() {
            @Override
            public void run() {
                try {
                    ServerSocket serverSocket = new ServerSocket(6492);
                    ModpackFixerMod.LOGGER.info("Listening for clients");
                    while (true) {
                        Socket clientSocket = serverSocket.accept();
                        clientProcessingPool.submit(new ClientTask(clientSocket));
                    }
                } catch (IOException e) {
                    throw new RuntimeException(e);
                }

            }
        };
        Thread serverThread = new Thread(serverTask);
        serverThread.start();
    }

    private static final Pattern commandArgPattern = Pattern.compile("((^|\\s)[a-zA-Z0-9\\-_]+=(([a-zA-Z0-9\\-_]+)|(\"[a-zA-Z0-9\\-_]+\")))*");

    private static class ClientTask implements Runnable {
        private final Socket clientSocket;
        private final BufferedWriter writer;

        private ClientTask(Socket clientSocket) {
            this.clientSocket = clientSocket;
            try {
                OutputStream output = clientSocket.getOutputStream();
                this.writer = new BufferedWriter(new OutputStreamWriter(output));
            } catch (IOException e) {
                throw new RuntimeException(e);
            }
        }

        public void writeLine(String str) {
            try {
                this.writer.write(str + "\n");
                this.writer.flush();
            } catch (IOException ignored) {}
        }

        @Override
        public void run() {
            Minecraft mc = Minecraft.getInstance();
            ModpackFixerMod.LOGGER.info("Client connected");

            try {
                InputStream input = clientSocket.getInputStream();
                BufferedReader reader = new BufferedReader(new InputStreamReader(input));

                String line;
                while ((line = reader.readLine()) != null) {
                    String[] cmdSplit = line.split(" ", 2);
                    String cmd = cmdSplit[0];
                    String argStr = cmdSplit.length >= 2 ? cmdSplit[1] : "";

                    Matcher matcher = commandArgPattern.matcher(argStr);
                    if (!matcher.find()) {
                        this.writeLine("ERROR: Command syntax error");
                        break;
                    }

                    CommandArgs args;
                    try {
                        args = CommandArgs.parse(argStr);
                    }  catch (Exception ignored) {
                        this.writeLine("ERROR: Command syntax error");
                        break;
                    }

                    boolean commandRan = false;
                    try {
                        for (CommandParser parser : CommandServer.commandParsers) {
                            Command command = parser.parse(cmd, args);
                            if (command == null) continue;
                            commandRan = true;
                            mc.execute(() -> {
                                try {
                                    command.run();
                                    this.writeLine("SUCCESS");
                                } catch (Exception e) {
                                  this.writeLine("ERROR: " + e.getMessage().replace("\n", " "));
                                }
                            });

                            break;
                        }
                    } catch (Exception e) {
                        commandRan = true;
                        this.writeLine("ERROR: " + e.getMessage().replace("\n", " "));
                    }
                    if (!commandRan) {
                        this.writeLine("ERROR: Command not found");
                    }
                }
                clientSocket.close();
            } catch (IOException e) {
                throw new RuntimeException(e);
            }
            ModpackFixerMod.LOGGER.info("Client disconnected");
        }
    }
}
