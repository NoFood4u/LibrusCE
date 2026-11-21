import 'package:flutter/material.dart';

import 'src/bindings/bindings.dart';
import "home_common.dart";

class MyAnnouncements extends StatelessWidget {
  const MyAnnouncements({super.key});

  @override
  Widget build(BuildContext context) {
    return StreamBuilder(
      stream: AnnouncementsUpdateOutput.rustSignalStream,
      builder: (context, snapshot) {
        final signalPack = AnnouncementsUpdateOutput.latestRustSignal;
        final child = processResultSignal(signalPack, () {
          final announcements = signalPack!.message.result!.announcements;
          return Padding(
            padding: EdgeInsets.only(left: 10, top: 10, right: 10),
            child: ListView(
              children: [
                for (var announcement in announcements)
                  announcementWidget(announcement),
              ].nonNulls.toList(),
            ),
          );
        });
        return Scaffold(
          body: child,
          floatingActionButton: makeUpdateButton(
            AnnouncementsUpdateInput().sendSignalToRust,
            signalPack == null || signalPack.message.result != null,
          ),
        );
      },
    );
  }
}

ExpandableView announcementWidget(Announcement announcement) {
  return ExpandableView(
    detailWidget: Text(
      "${announcement.content}\nAutor: ${announcement.user}",
      textScaler: textScaleSmall,
    ),
    child: Text("${announcement.date}: ${announcement.title}"),
  );
}
