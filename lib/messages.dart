import 'dart:async';

import 'package:flutter/material.dart';

import 'src/bindings/bindings.dart';
import "home_common.dart";

class MyMessages extends StatelessWidget {
  const MyMessages({super.key, required this.messenger});
  final ScaffoldMessengerState messenger;

  @override
  Widget build(BuildContext context) {
    return StreamBuilder(
      stream: MessagesUpdateOutput.rustSignalStream,
      builder: (context, snapshot) {
        final signalPack = MessagesUpdateOutput.latestRustSignal;
        final child = processResultSignal(signalPack, () {
          final messages = signalPack!.message.result!;
          return Padding(
            padding: EdgeInsets.only(left: 10, top: 10, right: 10),
            child: ListView(
              children: [
                for (final message in messages)
                  DownloadableView<MessageDetails>(
                    stream: MessageDetailsUpdateOutput.rustSignalStream,
                    id: message.id,
                    requestDetails: (id) =>
                        MessageDetailsUpdateInput(id: id).sendSignalToRust(),
                    makeDetailWidget: (details) => Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        ...[
                          for (final attachment in details.files)
                            DownloadAttachmentButton(
                              attachment: attachment,
                              messenger: messenger,
                            ),
                        ],
                        Text(details.content, textScaler: textScaleSmall),
                      ],
                    ),
                    child: Text(
                      "${message.date} ${message.user}: ${message.title}",
                    ),
                  ),
              ],
            ),
          );
        });
        return Scaffold(
          body: child,
          floatingActionButton: makeUpdateButton(
            MessagesUpdateInput().sendSignalToRust,
            signalPack == null || signalPack.message.result != null,
          ),
        );
      },
    );
  }
}

class DownloadAttachmentButton extends StatefulWidget {
  const DownloadAttachmentButton({
    super.key,
    required this.messenger,
    required this.attachment,
  });
  final ScaffoldMessengerState messenger;
  final Attachment attachment;
  @override
  State<StatefulWidget> createState() => DownloadAttachmentButtonState();
}

class DownloadAttachmentButtonState extends State<DownloadAttachmentButton>
    with AutomaticKeepAliveClientMixin {
  bool isDownloading = false;
  StreamSubscription? subscription;

  void downloadAttachment() async {
    setState(() {
      isDownloading = true;
    });

    subscription = DownloadAttachmentOutput.rustSignalStream.listen((
      signalPack,
    ) {
      if (widget.attachment.path != signalPack.message.path) return;
      subscription?.cancel();
      subscription = null;
      setState(() {
        isDownloading = false;
      });
      if (signalPack.message.success) {
        widget.messenger.showSnackBar(
          SnackBar(content: Text("Zapisano plik ${widget.attachment.name}")),
        );
      }
    });

    widget.messenger.showSnackBar(
      SnackBar(content: Text("Pobieranie pliku...")),
    );

    DownloadAttachmentInput(
      path: widget.attachment.path,
      filename: widget.attachment.name,
    ).sendSignalToRust();
  }

  @override
  void dispose() {
    subscription?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    super.build(context);
    return Padding(
      padding: EdgeInsets.symmetric(vertical: 10),
      child: OutlinedButton(
        onPressed: isDownloading ? null : () => downloadAttachment(),
        child: Padding(
          padding: EdgeInsets.only(right: 5, top: 10, bottom: 10),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            spacing: 2,
            children: [
              Icon(Icons.download, size: 30),
              Flexible(child: Text(widget.attachment.name)),
            ],
          ),
        ),
      ),
    );
  }

  @override
  bool get wantKeepAlive => true;
}
