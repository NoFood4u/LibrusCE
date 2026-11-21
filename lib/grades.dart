import 'package:flutter/material.dart';

import 'src/bindings/bindings.dart';
import "home_common.dart";

class MyGrades extends StatefulWidget {
  const MyGrades({super.key});
  @override
  State<StatefulWidget> createState() => MyGradesState();
}

class MyGradesState extends State<MyGrades>
    with
        SingleTickerProviderStateMixin,
        AutomaticKeepAliveClientMixin<MyGrades> {
  late TabController semesterTabController;

  @override
  void initState() {
    super.initState();
    semesterTabController = TabController(length: 2, vsync: this);
    semesterTabController.addListener(() {
      setState(() {});
    });
  }

  @override
  void dispose() {
    semesterTabController.dispose();
    super.dispose();
  }

  @override
  bool get wantKeepAlive => true;

  @override
  Widget build(BuildContext context) {
    super.build(context);
    return StreamBuilder(
      stream: GradesUpdateOutput.rustSignalStream,
      builder: (context, snapshot) {
        final signalPack = GradesUpdateOutput.latestRustSignal;
        final child = processResultSignal(signalPack, () {
          final subjectGrades = signalPack!.message.result!.grades;
          // [
          //   SubjectGrades(
          //     name: "test",
          //     semesters: [
          //       SemesterGrades(
          //         grades: [GradeEntry(info: "faosidf", value: "3")],
          //         tempAverage: 3.5,
          //         average: 1,
          //       ),
          //     ],
          //   ),
          // ];
          return Padding(
            padding: EdgeInsets.only(left: 10, top: 10, right: 10),
            child: ListView(
              children: [
                for (var subject in subjectGrades)
                  subject.semesters[semesterTabController.index].grades.isEmpty
                      ? null
                      : gradesWidget(subject, semesterTabController.index),
              ].nonNulls.toList(),
            ),
          );
        });
        return Scaffold(
          body: Scaffold(
            appBar: TabBar(
              controller: semesterTabController,
              tabs: [makePaddedText("Semestr 1"), makePaddedText("Semestr 2")],
            ),
            body: child,
          ),
          floatingActionButton: makeUpdateButton(
            GradesUpdateInput().sendSignalToRust,
            signalPack == null || signalPack.message.result != null,
          ),
        );
      },
    );
  }
}

Padding makePaddedText(String text) => Padding(
  padding: EdgeInsetsGeometry.symmetric(vertical: 10),
  child: Text(text),
);

ExpandableView gradesWidget(SubjectGrades subject, int semester) {
  final grades = subject.semesters[semester];
  return ExpandableView(
    detailWidget: Padding(
      padding: EdgeInsets.only(top: 3),
      child: Column(
        spacing: 10,
        children: [
          for (final grade in grades.grades)
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                gradeWidget(
                  grade.value,
                  padding: EdgeInsets.symmetric(horizontal: 10),
                  width: 50,
                ),
                Text(grade.info, textScaler: textScaleSmall),
              ],
            ),
        ],
      ),
    ),
    noDetailWidget: Wrap(
      alignment: WrapAlignment.start,
      children: [
        for (final grade in grades.grades)
          gradeWidget(
            grade.value,
            padding: EdgeInsets.only(left: 10, right: 10, top: 3),
          ),
      ],
    ),
    extraWidgets: [
      ...(grades.tempAverage == null
          ? []
          : [Text("Proponowana: ${grades.tempAverage}")]),
      ...(grades.average == null
          ? []
          : [Text("Ostateczna: ${grades.average}")]),
    ],
    child: Text(subject.name, textAlign: TextAlign.left),
  );
}

Container gradeWidget(
  String value, {
  EdgeInsetsGeometry? padding,
  double? width,
}) {
  return Container(
    padding: padding,
    width: width,
    decoration: value == "6"
        ? ShapeDecoration(
            shape: StarBorder(valleyRounding: 0.2, pointRounding: 0.4),
            shadows: [
              BoxShadow(
                color: Colors.yellow.shade400,
                spreadRadius: 1,
                blurRadius: 5,
                blurStyle: BlurStyle.outer,
              ),
            ],
          )
        : null,
    child: Text(value, textAlign: TextAlign.center),
  );
}
