import 'dart:async';

import 'package:flutter/material.dart';
import 'package:rinf/rinf.dart';

final colorWidgetBg = Colors.purple.shade900;
final colorText = Color.fromARGB(255, 240, 220, 70);
const textScaleSmall = TextScaler.linear(0.93);

Widget makeUpdateButton(void Function()? onPressed, bool visible) {
  return Visibility(
    visible: visible,
    child: FloatingActionButton(
      onPressed: onPressed,
      tooltip: 'Aktualizuj dane',
      foregroundColor: Colors.yellow.shade400,
      child: const Icon(Icons.update),
    ),
  );
}

Widget processResultSignal(
  RustSignalPack? signalPack,
  Widget Function() processor,
) {
  if (signalPack == null) {
    return const Center(child: Text('Brak danych ( -д-；)'));
  } else if (signalPack.message.result == null) {
    return const Center(child: Text('Pobieranie danych... ᕕ( ᐛ )ᕗ'));
  }
  return processor();
}

class ExpandableView extends StatefulWidget {
  const ExpandableView({
    super.key,
    required this.child,
    required this.detailWidget,
    this.noDetailWidget,
    this.extraWidgets = const [],
  });
  final Widget child;
  final Widget detailWidget;
  final Widget? noDetailWidget;
  final List<Widget> extraWidgets;

  @override
  State<StatefulWidget> createState() => ExpandableViewState();
}

class ExpandableViewState extends State<ExpandableView>
    with AutomaticKeepAliveClientMixin<ExpandableView> {
  var detailedView = false;

  @override
  bool get wantKeepAlive => true;

  @override
  Widget build(BuildContext context) {
    super.build(context);
    return Padding(
      padding: EdgeInsets.only(bottom: 10),
      child: GestureDetector(
        onTap: () {
          setState(() {
            detailedView = !detailedView;
          });
        },
        child: Container(
          color: colorWidgetBg,
          padding: EdgeInsets.all(10),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  Expanded(child: widget.child),
                  Icon(
                    detailedView ? Icons.arrow_upward : Icons.arrow_downward,
                    color: colorText,
                  ),
                ],
              ),
              ...(detailedView
                  ? [widget.detailWidget]
                  : [widget.noDetailWidget].nonNulls.toList()),
              ...widget.extraWidgets,
            ],
          ),
        ),
      ),
    );
  }
}

class DownloadableView<Details> extends StatefulWidget {
  const DownloadableView({
    super.key,
    required this.stream,
    required this.child,
    required this.makeDetailWidget,
    required this.id,
    required this.requestDetails,
  });
  final Stream stream;
  final Widget child;
  final Widget Function(Details) makeDetailWidget;
  final int id;
  final void Function(int) requestDetails;

  @override
  State<StatefulWidget> createState() => DownloadableViewState<Details>();
}

class DownloadableViewState<Details> extends State<DownloadableView<Details>>
    with AutomaticKeepAliveClientMixin<DownloadableView<Details>> {
  var detailedView = false;
  Details? details;
  StreamSubscription? subscription;

  void downloadDetails() async {
    if (details != null || subscription != null) return;
    subscription = widget.stream.listen((signalPack) {
      if (signalPack.message.id != widget.id) return;
      setState(() {
        details = signalPack.message.result;
      });
      subscription!.cancel();
      subscription = null;
    });
    widget.requestDetails(widget.id);
  }

  @override
  bool get wantKeepAlive => true;

  @override
  Widget build(BuildContext context) {
    super.build(context);
    return Padding(
      padding: EdgeInsets.only(bottom: 10),
      child: GestureDetector(
        onTap: () {
          if (widget.id == -1) return;
          setState(() {
            detailedView = !detailedView;
            if (detailedView) downloadDetails();
          });
        },
        child: Container(
          color: colorWidgetBg,
          padding: EdgeInsets.all(10),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  Expanded(child: widget.child),
                  ...(widget.id == -1
                      ? []
                      : [
                          Icon(
                            detailedView
                                ? Icons.arrow_upward
                                : details == null
                                ? Icons.download
                                : Icons.arrow_downward,
                            color: colorText,
                          ),
                        ]),
                ],
              ),
              ...(detailedView
                  ? (subscription != null
                        ? [Text("Pobieranie danych... ᕕ( ᐛ )ᕗ")]
                        : details == null
                        ? [Text("Brak danych ( -д-；)")]
                        : [widget.makeDetailWidget(details!)])
                  : []),
            ],
          ),
        ),
      ),
    );
  }
}
