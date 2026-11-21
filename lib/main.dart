import 'dart:async';
import 'dart:ui';

import 'package:flutter/material.dart';
import 'package:librus_catboy_edition/messages.dart';
import 'package:rinf/rinf.dart';

import 'src/bindings/bindings.dart';
import 'login.dart';
import "grades.dart";
import "timetable.dart";
import "error_handler.dart";
import "calendar.dart";
import "announcements.dart";
import "home_common.dart";

// import "schedule.dart";

Future<void> main() async {
  await initializeRust(assignRustSignal);
  runApp(const MyApp());
}

class MyApp extends StatefulWidget {
  const MyApp({super.key});
  @override
  State<MyApp> createState() => _MyAppState();
}

class _MyAppState extends State<MyApp> {
  late final AppLifecycleListener _listener;

  @override
  void initState() {
    super.initState();
    _listener = AppLifecycleListener(
      onExitRequested: () async {
        finalizeRust();
        return AppExitResponse.exit;
      },
    );
  }

  @override
  void dispose() {
    _listener.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Librus Catboy Edition',
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(
          seedColor: Colors.purple.shade800,
          brightness: MediaQuery.platformBrightnessOf(context),
        ),
        textTheme: Theme.of(context).textTheme.apply(
          fontSizeFactor: 1.3,
          fontFamily: "Blysk",
          bodyColor: colorText,
        ),
        useMaterial3: true,
      ),
      home: const MyHomePage(),
    );
  }
}

class MyHomePage extends StatelessWidget {
  const MyHomePage({super.key});

  @override
  Widget build(BuildContext context) {
    final builder = StreamBuilder(
      stream: ConfigOutput.rustSignalStream,
      builder: (context, snapshot) {
        final config = snapshot.data?.message;
        return DefaultTabController(
          length: 6,
          child: Scaffold(
            appBar: TabBar(
              tabs: [
                makeTab(Icons.person),
                makeTab(Icons.grade),
                makeTab(Icons.schedule),
                makeTab(Icons.calendar_month),
                makeTab(Icons.mail),
                makeTab(Icons.announcement),
              ],
            ),
            body: TabBarView(
              children: [
                LoginPage(config: config),
                MyGrades(),
                MyTimetable(),
                MyCalendar(),
                MyMessages(messenger: ScaffoldMessenger.of(context)),
                MyAnnouncements(),
              ],
            ),
          ),
        );
      },
    );
    return ErrorHandlerWidget(
      messenger: ScaffoldMessenger.of(context),
      child: builder,
    );
  }
}

Tab makeTab(IconData icon) {
  return Tab(
    height: 80,
    icon: Container(
      alignment: AlignmentGeometry.bottomCenter,
      padding: EdgeInsets.only(bottom: 10),
      child: Icon(icon),
    ),
  );
}
