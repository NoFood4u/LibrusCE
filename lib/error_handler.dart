import 'dart:async';

import 'package:flutter/material.dart';
import 'package:rinf/rinf.dart';

import 'src/bindings/bindings.dart';

class ErrorHandlerWidget extends StatefulWidget {
  const ErrorHandlerWidget({
    super.key,
    required this.messenger,
    required this.child,
  });
  final ScaffoldMessengerState messenger;
  final Widget child;
  @override
  State<ErrorHandlerWidget> createState() => ErrorHandlerWidgetState();
}

class ErrorHandlerWidgetState extends State<ErrorHandlerWidget> {
  StreamSubscription<RustSignalPack<ErrorOutput>>? errorSubscription;

  @override
  void initState() {
    super.initState();
    errorSubscription = ErrorOutput.rustSignalStream.listen((signalPack) {
      final errorMessage = signalPack.message.message;
      widget.messenger.showSnackBar(SnackBar(content: Text(errorMessage)));
    });
  }

  @override
  void dispose() {
    errorSubscription?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return widget.child;
  }
}
