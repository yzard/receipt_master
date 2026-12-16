import 'dart:async';

import '../l10n/catalog.dart';
import '../l10n/strings.dart';

import 'dart:io';
import 'dart:convert';

import 'package:crypto/crypto.dart';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../data/auth_session.dart';
import '../data/backend_connection.dart';
import '../data/store.dart';
import 'app_theme.dart';
import 'common.dart';
import 'home.dart';

class AccountGate extends StatefulWidget {
  final AppStore store;
  final String zone;
  final Appearance appearance;
  final AuthSession session;
  const AccountGate({
    super.key,
    required this.store,
    required this.zone,
    required this.appearance,
    required this.session,
  });
  @override
  State<AccountGate> createState() => _AccountGateState();
}

class _AccountGateState extends State<AccountGate> {
  String? account;
  AppStore? scoped;
  @override
  void initState() {
    super.initState();
    widget.session.addListener(loadTranslations);
    loadTranslations();
  }

  void loadTranslations() {
    unawaited(() async {
      try {
        await TranslationCatalog.instance.load(
          origin: await widget.session.origin(),
          client: widget.session.client,
          cacheRoot: widget.store.cacheRoot,
        );
      } catch (_) {
        // Login stays usable through an outage; Settings provides an explicit retry.
      }
    }());
  }

  @override
  void dispose() {
    widget.session.removeListener(loadTranslations);
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: widget.session,
    builder: (context, _) {
      final user = widget.session.user;
      if (user == null) return LoginPage(session: widget.session);
      if (user['must_change_password'] == true) {
        return PasswordPage(session: widget.session, requiredChange: true);
      }
      final identity = '${widget.session.endpoint}|${user['user_id']}';
      if (account != identity) {
        account = identity;
        final scopeAccount = account;
        final cacheKey = sha256.convert(utf8.encode(account!));
        final root = '${widget.store.cacheRoot}/accounts/$cacheKey';
        final cache = Directory(root);
        if (!cache.existsSync() &&
            widget.session.endpoint == 'https://app.zhuoyin.info/receipts/') {
          for (final old in [
            'https://receipts.zhuoyin.info/',
            'https://receipts.zhuoyin.info',
          ]) {
            final previousKey = sha256.convert(
              utf8.encode("$old|${user['user_id']}"),
            );
            final previous = Directory(
              '${widget.store.cacheRoot}/accounts/$previousKey',
            );
            if (previous.existsSync()) {
              previous.renameSync(root);
              break;
            }
          }
        }
        cache.createSync(recursive: true);
        Future<BackendConnection> connection(String? rejectedToken) async {
          if ('${widget.session.endpoint}|${widget.session.user?['user_id']}' !=
              scopeAccount) {
            throw StateError('账户已变更，上传已暂停');
          }
          final result = rejectedToken == null
              ? await widget.session.connection()
              : await widget.session.recoverAuthentication(rejectedToken);
          if ('${widget.session.endpoint}|${widget.session.user?['user_id']}' !=
              scopeAccount) {
            throw StateError('账户已变更，上传已暂停');
          }
          return result;
        }

        scoped = AppStore(
          root,
          client: widget.store.client,
          configuration: () => connection(null),
        )..recoverAuthentication = connection;
      }
      return HomePage(
        key: ValueKey(account),
        store: scoped!,
        zone: widget.zone,
        appearance: widget.appearance,
      );
    },
  );
}

class LoginPage extends StatefulWidget {
  final AuthSession session;
  const LoginPage({super.key, required this.session});
  @override
  State<LoginPage> createState() => _LoginPageState();
}

class _LoginPageState extends State<LoginPage> {
  final endpoint = TextEditingController(),
      username = TextEditingController(),
      password = TextEditingController();
  final form = GlobalKey<FormState>();
  bool busy = false;
  String? error;
  @override
  void initState() {
    super.initState();
    endpoint.text = widget.session.endpoint;
  }

  @override
  void dispose() {
    endpoint.dispose();
    username.dispose();
    password.dispose();
    super.dispose();
  }

  Future<void> submit() async {
    if (busy || !form.currentState!.validate()) return;
    setState(() => busy = true);
    try {
      await widget.session.login(endpoint.text, username.text, password.text);
      TextInput.finishAutofillContext(
        shouldSave: widget.session.user?['must_change_password'] != true,
      );
    } catch (e) {
      if (mounted) setState(() => error = e.toString());
    } finally {
      if (mounted) setState(() => busy = false);
    }
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    body: Center(
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 400),
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(28),
          child: Form(
            key: form,
            child: AutofillGroup(
              onDisposeAction: AutofillContextAction.cancel,
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Align(
                    alignment: Alignment.centerLeft,
                    child: const ReceiptMark(size: 56),
                  ),
                  const SizedBox(height: Space.x2l),
                  Text(
                    'Receipt Master',
                    style: Theme.of(context).textTheme.headlineLarge,
                  ),
                  const SizedBox(height: 6),
                  Text(
                    context.tr("登录，继续整理你的生活账目。"),
                    style: Theme.of(context).textTheme.bodyLarge
                        ?.copyWith(color: AppPalette.muted(context)),
                  ),
                  const SizedBox(height: Space.x3l),
                  if (error != null) Notice(error!, tone: NoticeTone.error),
                  TextFormField(
                    controller: endpoint,
                    decoration: InputDecoration(labelText: context.tr("服务地址")),
                    keyboardType: TextInputType.url,
                    validator: (v) =>
                        v!.trim().isEmpty ? context.tr("请填写服务地址") : null,
                  ),
                  const SizedBox(height: Space.xl),
                  TextFormField(
                    controller: username,
                    decoration: InputDecoration(labelText: context.tr("用户名")),
                    autofillHints: const [AutofillHints.username],
                    autocorrect: false,
                    enableSuggestions: false,
                    textInputAction: TextInputAction.next,
                    validator: (v) =>
                        v!.trim().isEmpty ? context.tr("请填写用户名") : null,
                  ),
                  const SizedBox(height: Space.xl),
                  TextFormField(
                    controller: password,
                    decoration: InputDecoration(labelText: context.tr("密码")),
                    obscureText: true,
                    autofillHints: const [AutofillHints.password],
                    autocorrect: false,
                    enableSuggestions: false,
                    textInputAction: TextInputAction.done,
                    onFieldSubmitted: (_) => submit(),
                    validator: (v) => v!.isEmpty ? context.tr("请填写密码") : null,
                  ),
                  const SizedBox(height: 24),
                  FilledButton(
                    style: FilledButton.styleFrom(
                      minimumSize: const Size(0, 52),
                    ),
                    onPressed: busy ? null : submit,
                    child: Text(busy ? context.tr("正在登录…") : context.tr("登录")),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    ),
  );
}

class PasswordPage extends StatefulWidget {
  final AuthSession session;
  final bool requiredChange;
  const PasswordPage({
    super.key,
    required this.session,
    required this.requiredChange,
  });
  @override
  State<PasswordPage> createState() => _PasswordPageState();
}

class _PasswordPageState extends State<PasswordPage> {
  final username = TextEditingController(),
      old = TextEditingController(),
      password = TextEditingController(),
      repeat = TextEditingController();
  final form = GlobalKey<FormState>();
  bool busy = false;
  String? error;
  @override
  void initState() {
    super.initState();
    username.text = widget.session.user?['username'] as String? ?? '';
  }

  @override
  void dispose() {
    username.dispose();
    old.dispose();
    password.dispose();
    repeat.dispose();
    super.dispose();
  }

  Future<void> submit() async {
    if (busy || !form.currentState!.validate()) return;
    setState(() => busy = true);
    try {
      await widget.session.connection();
      await widget.session.changePassword(old.text, password.text);
      TextInput.finishAutofillContext(shouldSave: true);
      if (mounted && !widget.requiredChange) Navigator.pop(context);
    } catch (e) {
      if (mounted) setState(() => error = e.toString());
    } finally {
      if (mounted) setState(() => busy = false);
    }
  }

  @override
  Widget build(BuildContext context) => PopScope(
    canPop: !widget.requiredChange,
    child: Scaffold(
      appBar: AppBar(
        automaticallyImplyLeading: !widget.requiredChange,
        title: Text(context.tr("修改密码")),
      ),
      body: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 440),
          child: ListView(
            shrinkWrap: true,
            padding: const EdgeInsets.all(24),
            children: [
              if (widget.requiredChange)
                Notice(context.tr("首次登录或管理员重置后，必须修改密码才能使用。")),
              if (error != null) Notice(error!, tone: NoticeTone.error),
              Form(
                key: form,
                child: AutofillGroup(
                  onDisposeAction: AutofillContextAction.cancel,
                  child: Column(
                    children: [
                      TextFormField(
                        controller: username,
                        readOnly: true,
                        autofillHints: const [AutofillHints.username],
                        decoration: InputDecoration(
                          labelText: context.tr("用户名"),
                        ),
                      ),
                      const SizedBox(height: Space.xl),
                      TextFormField(
                        controller: old,
                        obscureText: true,
                        autofillHints: const [AutofillHints.password],
                        autocorrect: false,
                        enableSuggestions: false,
                        textInputAction: TextInputAction.next,
                        decoration: InputDecoration(
                          labelText: context.tr("当前密码"),
                        ),
                        validator: (v) =>
                            v!.isEmpty ? context.tr("请填写当前密码") : null,
                      ),
                      const SizedBox(height: Space.xl),
                      TextFormField(
                        controller: password,
                        obscureText: true,
                        autofillHints: const [AutofillHints.newPassword],
                        autocorrect: false,
                        enableSuggestions: false,
                        textInputAction: TextInputAction.next,
                        decoration: InputDecoration(
                          labelText: context.tr("新密码（至少 12 个字符）"),
                        ),
                        validator: (v) => (v?.runes.length ?? 0) < 12
                            ? context.tr("至少 12 个字符")
                            : null,
                      ),
                      const SizedBox(height: Space.xl),
                      TextFormField(
                        controller: repeat,
                        obscureText: true,
                        autofillHints: const [AutofillHints.newPassword],
                        autocorrect: false,
                        enableSuggestions: false,
                        textInputAction: TextInputAction.done,
                        onFieldSubmitted: (_) => submit(),
                        decoration: InputDecoration(
                          labelText: context.tr("再次输入新密码"),
                        ),
                        validator: (v) =>
                            v != password.text ? context.tr("两次密码不一致") : null,
                      ),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 24),
              FilledButton(
                style: FilledButton.styleFrom(minimumSize: const Size(0, 52)),
                onPressed: busy ? null : submit,
                child: Text(busy ? context.tr("正在保存…") : context.tr("修改密码")),
              ),
              if (widget.requiredChange)
                Center(
                  child: TextButton(
                    style: TextButton.styleFrom(
                      foregroundColor: AppPalette.muted(context),
                    ),
                    onPressed: busy ? null : widget.session.logout,
                    child: Text(context.tr("退出登录")),
                  ),
                ),
            ],
          ),
        ),
      ),
    ),
  );
}

class UsersPage extends StatefulWidget {
  final AuthSession session;
  const UsersPage({super.key, required this.session});
  @override
  State<UsersPage> createState() => _UsersPageState();
}

class _UsersPageState extends State<UsersPage> {
  List<Map<String, dynamic>>? users;
  String? error;
  bool busy = false;
  @override
  void initState() {
    super.initState();
    load();
  }

  Future<void> load() async {
    try {
      final rows = await widget.session.users();
      if (mounted) setState(() => users = rows);
    } catch (e) {
      if (mounted) setState(() => error = e.toString());
    }
  }

  Future<void> create() async {
    final name = TextEditingController(), password = TextEditingController();
    final accepted = await showDialog<bool>(
      context: context,
      builder: (c) => AlertDialog(
        title: Text(context.tr("创建用户")),
        scrollable: true,
        content: AutofillGroup(
          onDisposeAction: AutofillContextAction.cancel,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              TextField(
                controller: name,
                autofillHints: const [AutofillHints.newUsername],
                autocorrect: false,
                enableSuggestions: false,
                decoration: InputDecoration(labelText: context.tr("用户名")),
              ),
              const SizedBox(height: Space.lg),
              TextField(
                controller: password,
                obscureText: true,
                autofillHints: const [AutofillHints.newPassword],
                autocorrect: false,
                enableSuggestions: false,
                decoration: InputDecoration(
                  labelText: context.tr("临时密码（至少 12 个字符）"),
                ),
              ),
            ],
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(c, false),
            child: Text(context.tr("取消")),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(c, true),
            child: Text(context.tr("创建")),
          ),
        ],
      ),
    );
    if (accepted == true) {
      await action(() => widget.session.createUser(name.text, password.text));
    }
    name.dispose();
    password.dispose();
  }

  Future<void> action(Future<void> Function() f) async {
    if (busy) return;
    setState(() => busy = true);
    try {
      await f();
      await load();
    } catch (e) {
      if (mounted) showError(context, e);
    } finally {
      if (mounted) setState(() => busy = false);
    }
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(
      title: Text(context.tr("用户管理")),
      actions: [
        IconButton(
          tooltip: context.tr("创建用户"),
          onPressed: busy ? null : create,
          icon: const Icon(Icons.person_add_outlined),
        ),
      ],
    ),
    body: ListView(
      padding: const EdgeInsets.all(Space.lg),
      children: [
        if (error != null) Notice(error!, tone: NoticeTone.error),
        if (users == null) const LinearProgressIndicator(),
        if (users case final rows? when rows.isNotEmpty)
          Card(
            child: Column(
              children: [
                for (final (index, user) in rows.indexed) ...[
                  if (index > 0) const Divider(),
                  userTile(context, user),
                ],
              ],
            ),
          ),
      ],
    ),
  );

  Widget userTile(BuildContext context, Map<String, dynamic> user) {
    final scheme = Theme.of(context).colorScheme;
    final username = user['username'] as String;
    final admin = user['is_admin'] == true;
    return ListTile(
      leading: CircleAvatar(
        radius: 18,
        backgroundColor: scheme.surfaceContainerHigh,
        foregroundColor: scheme.onSurface,
        child: Text(
          username.isEmpty
              ? ''
              : String.fromCharCode(username.runes.first).toUpperCase(),
        ),
      ),
      title: Text(username, style: Theme.of(context).textTheme.titleSmall),
      subtitle: admin
          ? Semantics(
              label: context.tr("元用户 · 不可删除"),
              excludeSemantics: true,
              child: Wrap(
                crossAxisAlignment: WrapCrossAlignment.center,
                spacing: Space.sm,
                runSpacing: Space.xs,
                children: [
                  StatusBadge(label: context.tr("元用户"), tone: NoticeTone.info),
                  Text(context.tr("不可删除")),
                ],
              ),
            )
          : user['must_change_password'] == true
          ? Align(
              alignment: Alignment.centerLeft,
              child: StatusBadge(
                label: context.tr("首次登录需要改密"),
                tone: NoticeTone.warning,
              ),
            )
          : Text(context.tr("普通用户")),
      trailing: admin
          ? const Icon(Icons.shield_outlined)
          : IconButton(
              tooltip: context.tr("删除用户"),
              icon: Icon(Icons.delete_outline, color: scheme.error),
              onPressed: busy
                  ? null
                  : () async {
                      if (await confirm(
                        context,
                        context.tr("删除用户？"),
                        context.tr("该用户的会话会被撤销，收据和照片会删除。"),
                        destructive: true,
                      )) {
                        await action(
                          () => widget.session.deleteUser(user['user_id']),
                        );
                      }
                    },
            ),
    );
  }
}
