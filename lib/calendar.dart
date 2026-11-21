import 'package:flutter/material.dart';

import 'src/bindings/bindings.dart';
import "home_common.dart";

class MyCalendar extends StatefulWidget {
  const MyCalendar({super.key});
  @override
  State<StatefulWidget> createState() => MyCalendarState();
}

class MyCalendarState extends State<MyCalendar>
    with AutomaticKeepAliveClientMixin {
  int month = 1;
  int year = 1970;
  @override
  void initState() {
    super.initState();
    final now = DateTime.now();
    month = now.month;
    year = now.year;
  }

  void updateCalendar() {
    CalendarUpdateInput(month: month, year: year).sendSignalToRust();
  }

  @override
  Widget build(BuildContext context) {
    super.build(context);
    return StreamBuilder(
      stream: CalendarUpdateOutput.rustSignalStream,
      builder: (context, snapshot) {
        if (snapshot.data != null && snapshot.data!.message.result != null) {
          month = snapshot.data!.message.result!.month;
          year = snapshot.data!.message.result!.year;
        }
        final signalPack = CalendarUpdateOutput.latestRustSignal;
        final child = processResultSignal(signalPack, () {
          final events = signalPack!.message.result!.events;
          return Padding(
            padding: EdgeInsets.symmetric(horizontal: 10),
            child: ListView(
              children: [
                for (var event in events)
                  DownloadableView<EventDetails>(
                    stream: CalendarEventUpdateOutput.rustSignalStream,
                    id: event.id,
                    requestDetails: (id) =>
                        CalendarEventUpdateInput(id: id).sendSignalToRust(),
                    makeDetailWidget: (details) => Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          "Nauczyciel: ${details.teacher}",
                          textScaler: textScaleSmall,
                        ),
                        Text(
                          "Dodano: ${details.added}",
                          textScaler: textScaleSmall,
                        ),
                        details.room == ""
                            ? null
                            : Text(
                                "Sala: ${details.room}",
                                textScaler: textScaleSmall,
                              ),
                        details.timespan == null
                            ? null
                            : Text(
                                "Okres: ${details.timespan}",
                                textScaler: textScaleSmall,
                              ),
                        Text(
                          "Opis: ${details.description}",
                          textScaler: textScaleSmall,
                        ),
                      ].nonNulls.toList(),
                    ),
                    child: Text(
                      "${event.day}: ${event.title}",
                      textAlign: TextAlign.left,
                    ),
                  ),
              ],
            ),
          );
        });
        return Scaffold(
          body: Scaffold(
            appBar: PreferredSize(
              preferredSize: Size(0, 6969),
              child: Padding(
                padding: EdgeInsets.all(5),
                child: Row(
                  children: [
                    IconButton(
                      icon: Icon(Icons.arrow_circle_left, size: 40),
                      onPressed: () {
                        month -= 1;
                        if (month < 1) {
                          month = 12;
                          year -= 1;
                        }
                        updateCalendar();
                      },
                    ),
                    Expanded(
                      child: Text(
                        "$year-$month",
                        textAlign: TextAlign.center,
                        textScaler: TextScaler.linear(1.8),
                      ),
                    ),
                    IconButton(
                      icon: Icon(Icons.arrow_circle_right, size: 40),
                      onPressed: () {
                        month += 1;
                        if (month > 12) {
                          month = 1;
                          year += 1;
                        }
                        updateCalendar();
                      },
                    ),
                  ],
                ),
              ),
            ),
            body: child,
          ),
          floatingActionButton: makeUpdateButton(
            updateCalendar,
            signalPack == null || signalPack.message.result != null,
          ),
        );
      },
    );
  }

  @override
  bool get wantKeepAlive => true;
}
