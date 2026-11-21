import 'package:flutter/material.dart';

import 'src/bindings/bindings.dart';

class LoginPage extends StatefulWidget {
  const LoginPage({super.key, this.config});
  final ConfigOutput? config;

  @override
  State<LoginPage> createState() => LoginPageState();
}

class LoginPageState extends State<LoginPage> {
  TextEditingController loginController = TextEditingController();
  TextEditingController passwordController = TextEditingController();

  @override
  void dispose() {
    super.dispose();
    loginController.dispose();
    passwordController.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final loginStreamBuilder = StreamBuilder(
      stream: LoginOutput.rustSignalStream,
      builder: (context, snapshot) {
        final signalPack = snapshot.data;
        final isInitial = signalPack == null;
        final isSuccess = signalPack?.message.result?.success;
        final loggedInPage = Column(
          mainAxisAlignment: MainAxisAlignment.center,
          spacing: 100,
          children: [
            Text("Zalogowano jako: ${widget.config?.login}"),
            ElevatedButton(
              child: Padding(
                padding: EdgeInsetsGeometry.all(10),
                child: Text("Wyloguj"),
              ),
              onPressed: () {
                LogoutInput().sendSignalToRust();
              },
            ),
          ],
        );
        final formPage = Padding(
          padding: EdgeInsets.symmetric(horizontal: 100),
          child: Column(
            children: [
              Padding(
                padding: EdgeInsets.only(top: 100),
                child: TextField(
                  controller: loginController,
                  decoration: InputDecoration(
                    icon: Icon(Icons.person),
                    labelText: "Login",
                  ),
                ),
              ),
              Padding(
                padding: EdgeInsets.only(top: 100),
                child: TextField(
                  obscureText: true,
                  controller: passwordController,
                  decoration: InputDecoration(
                    icon: Icon(Icons.key),
                    labelText: "Hasło",
                  ),
                ),
              ),
              Padding(
                padding: EdgeInsets.only(top: 100),
                child: ElevatedButton(
                  onPressed: !isInitial && isSuccess == null
                      ? null
                      : () {
                          LoginInput(
                            login: loginController.text,
                            password: passwordController.text,
                          ).sendSignalToRust();
                        },
                  child: Padding(
                    padding: EdgeInsetsGeometry.all(10),
                    child: Text("Zaloguj"),
                  ),
                ),
              ),
              Padding(
                padding: EdgeInsets.only(top: 100),
                child: Text(
                  isSuccess == true
                      ? "Zalogowano"
                      : isSuccess == false
                      ? "Nie udało się zalogować"
                      : "",
                ),
              ),
            ],
          ),
        );
        return Center(
          child: widget.config == null || widget.config?.login == ""
              ? formPage
              : loggedInPage,
        );
      },
    );
    return loginStreamBuilder;
  }
}
