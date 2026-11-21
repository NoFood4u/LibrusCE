import 'package:flutter/material.dart';

import 'src/bindings/bindings.dart';
import "home_common.dart";

class MyTimetable extends StatelessWidget {
  const MyTimetable({super.key});

  @override
  Widget build(BuildContext context) {
    return StreamBuilder(
      stream: TimetableUpdateOutput.rustSignalStream,
      builder: (context, snapshot) {
        final signalPack = TimetableUpdateOutput.latestRustSignal;
        final child = processResultSignal(signalPack, () {
          final days = signalPack!.message.result!.days;
          final dayNames = [
            "Poniedziałek",
            "Wtorek",
            "Środa",
            "Czwartek",
            "Piątek",
            "Sobota",
            "Niedziela",
          ];
          return ListView(
            padding: EdgeInsets.only(left: 10, top: 10, right: 10, bottom: 80),
            children: [
              for (var dayIdx = 0; dayIdx < days.length; dayIdx++)
                Padding(
                  padding: EdgeInsetsGeometry.only(bottom: 10),
                  child: Column(
                    spacing: 10,
                    children:
                        [
                          Container(
                            padding: EdgeInsetsGeometry.symmetric(vertical: 10),
                            color: Colors.pink.shade900,
                            width: double.infinity,
                            child: Text(
                              dayNames[dayIdx],
                              textAlign: TextAlign.center,
                              textScaler: TextScaler.linear(1.4),
                            ),
                          ),
                        ] +
                        [
                          for (final lesson in days[dayIdx])
                            makeLessonWidget(lesson),
                        ],
                  ),
                ),
            ],
          );
        });
        return Scaffold(
          body: Center(child: child),
          floatingActionButton: makeUpdateButton(
            TimetableUpdateInput().sendSignalToRust,
            signalPack == null || signalPack.message.result != null,
          ),
        );
      },
    );
  }
}

Widget makeLessonText(Lesson lesson) {
  return Column(
    children: [
      Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Expanded(
            child: Padding(
              padding: EdgeInsets.only(right: 10),
              child: Text(lesson.subject),
            ),
          ),
          ...(lesson.room == null ? [] : [Text(lesson.room!)]),
        ],
      ),
      Row(
        crossAxisAlignment: CrossAxisAlignment.end,
        children: [
          Expanded(
            child: Padding(
              padding: EdgeInsets.only(right: 10),
              child: Text(lesson.teacher),
            ),
          ),
          Text(lesson.time),
        ],
      ),
    ],
  );
}

Container makeLessonWidget(Lesson lesson) {
  const padding = EdgeInsets.all(10);
  switch (lesson.status) {
    case LessonStatus.normal:
      return Container(
        padding: padding,
        width: double.infinity,
        color: Colors.purple.shade900,
        child: makeLessonText(lesson),
      );
    case LessonStatus.substitution:
      return Container(
        padding: padding,
        width: double.infinity,
        color: Colors.blue.shade900,
        child: Column(children: [makeLessonText(lesson), Text("Zastępstwo")]),
      );
    case LessonStatus.cancelled:
      return Container(
        padding: padding,
        width: double.infinity,
        color: Colors.grey.shade900,
        child: Column(children: [makeLessonText(lesson), Text("Odwołane")]),
      );
    case LessonStatus.moved:
      return Container(
        padding: padding,
        width: double.infinity,
        color: Color.fromARGB(255, 40, 30, 90),
        child: Column(children: [makeLessonText(lesson), Text("Przesunięte")]),
      );
  }
}
