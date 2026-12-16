import '../l10n/strings.dart';
import '../l10n/catalog.dart';

import 'dart:io';
import 'dart:ui';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:path/path.dart' as p;

/// Appearance and interface language are device preferences.
/// Receipt and recognition data stay on the server.
class Appearance extends ChangeNotifier {
  Appearance(this.root);

  final String root;
  ThemeMode mode = ThemeMode.system;
  Locale locale = const Locale('zh');

  File get _languageFile => File(p.join(root, 'language.txt'));

  File get _file => File(p.join(root, 'appearance.txt'));

  Future<void> load() async {
    try {
      if (await _file.exists()) {
        mode = switch ((await _file.readAsString()).trim()) {
          'light' => ThemeMode.light,
          'dark' => ThemeMode.dark,
          _ => ThemeMode.system,
        };
      }
    } on FileSystemException {
      mode = ThemeMode.system;
    }
    try {
      if (await _languageFile.exists()) {
        final code = (await _languageFile.readAsString()).trim();
        locale = RegExp(r'^[a-z]{2,3}(?:-[A-Za-z0-9]{2,8})*$').hasMatch(code)
            ? InterfaceLanguage(code, code).locale
            : TranslationCatalog.instance.defaultLocale;
      }
    } on FileSystemException {
      locale = const Locale('zh');
    }
    notifyListeners();
  }

  Future<void> setLocale(Locale value) async {
    if (!ReceiptLocalizations.supportedLocales.contains(value)) {
      throw ArgumentError.value(value, 'locale', 'Unsupported language');
    }
    if (locale == value) return;
    final previous = locale;
    locale = value;
    notifyListeners();
    try {
      await _languageFile.writeAsString(value.toLanguageTag(), flush: true);
    } catch (_) {
      locale = previous;
      notifyListeners();
      rethrow;
    }
  }

  Future<void> setMode(ThemeMode value) async {
    if (mode == value) return;
    final previous = mode;
    mode = value;
    notifyListeners();
    try {
      await _file.writeAsString(value.name, flush: true);
    } catch (_) {
      mode = previous;
      notifyListeners();
      rethrow;
    }
  }
}

abstract final class Space {
  static const xs = 4.0,
      sm = 8.0,
      md = 12.0,
      lg = 16.0,
      xl = 20.0,
      x2l = 24.0,
      x3l = 32.0,
      x4l = 40.0;
}

abstract final class Motion {
  static const fast = Duration(milliseconds: 120);
  static const base = Duration(milliseconds: 180);
  static const slow = Duration(milliseconds: 260);
  static const standard = Cubic(.2, 0, 0, 1);
}

@immutable
class ReceiptTokens extends ThemeExtension<ReceiptTokens> {
  const ReceiptTokens({
    required this.text3,
    required this.success,
    required this.successSoft,
    required this.warning,
    required this.warningSoft,
    required this.warningTint,
    required this.warningBorder,
    required this.dangerTint,
    required this.dangerBorder,
    required this.info,
    required this.infoSoft,
    required this.photoBg,
    required this.chart,
  });

  final Color text3,
      success,
      successSoft,
      warning,
      warningSoft,
      warningTint,
      warningBorder,
      dangerTint,
      dangerBorder,
      info,
      infoSoft,
      photoBg;
  final List<Color> chart;

  static const _chart = [
    Color(0xFF434343),
    Color(0xFF929292),
    Color(0xFF656565),
    Color(0xFFb0b0b0),
    Color(0xFF787878),
    Color(0xFF555555),
    Color(0xFF9f9f9f),
  ];

  static const light = ReceiptTokens(
    text3: Color(0xFF686868),
    success: Color(0xFF252525),
    successSoft: Color(0xFFeeeeee),
    warning: Color(0xFF484848),
    warningSoft: Color(0xFFededed),
    warningTint: Color(0xFFf8f8f8),
    warningBorder: Color(0xFFb6b6b6),
    dangerTint: Color(0xFFFEF4F3),
    dangerBorder: Color(0xFFF4B4AE),
    info: Color(0xFF353535),
    infoSoft: Color(0xFFededed),
    photoBg: Color(0xFF272727),
    chart: _chart,
  );

  static const dark = ReceiptTokens(
    text3: Color(0xFFa1a1a1),
    success: Color(0xFFefefef),
    successSoft: Color(0xFF2f2f2f),
    warning: Color(0xFFe6e6e6),
    warningSoft: Color(0xFF303030),
    warningTint: Color(0xFF212121),
    warningBorder: Color(0xFF545454),
    dangerTint: Color(0xFF261515),
    dangerBorder: Color(0xFF6B2B2B),
    info: Color(0xFFeeeeee),
    infoSoft: Color(0xFF303030),
    photoBg: Color(0xFF060606),
    chart: _chart,
  );

  @override
  ReceiptTokens copyWith({
    Color? text3,
    Color? success,
    Color? successSoft,
    Color? warning,
    Color? warningSoft,
    Color? warningTint,
    Color? warningBorder,
    Color? dangerTint,
    Color? dangerBorder,
    Color? info,
    Color? infoSoft,
    Color? photoBg,
    List<Color>? chart,
  }) => ReceiptTokens(
    text3: text3 ?? this.text3,
    success: success ?? this.success,
    successSoft: successSoft ?? this.successSoft,
    warning: warning ?? this.warning,
    warningSoft: warningSoft ?? this.warningSoft,
    warningTint: warningTint ?? this.warningTint,
    warningBorder: warningBorder ?? this.warningBorder,
    dangerTint: dangerTint ?? this.dangerTint,
    dangerBorder: dangerBorder ?? this.dangerBorder,
    info: info ?? this.info,
    infoSoft: infoSoft ?? this.infoSoft,
    photoBg: photoBg ?? this.photoBg,
    chart: chart ?? this.chart,
  );

  @override
  ReceiptTokens lerp(ReceiptTokens? other, double t) {
    if (other == null) return this;
    return ReceiptTokens(
      text3: Color.lerp(text3, other.text3, t)!,
      success: Color.lerp(success, other.success, t)!,
      successSoft: Color.lerp(successSoft, other.successSoft, t)!,
      warning: Color.lerp(warning, other.warning, t)!,
      warningSoft: Color.lerp(warningSoft, other.warningSoft, t)!,
      warningTint: Color.lerp(warningTint, other.warningTint, t)!,
      warningBorder: Color.lerp(warningBorder, other.warningBorder, t)!,
      dangerTint: Color.lerp(dangerTint, other.dangerTint, t)!,
      dangerBorder: Color.lerp(dangerBorder, other.dangerBorder, t)!,
      info: Color.lerp(info, other.info, t)!,
      infoSoft: Color.lerp(infoSoft, other.infoSoft, t)!,
      photoBg: Color.lerp(photoBg, other.photoBg, t)!,
      chart: t < .5 ? chart : other.chart,
    );
  }
}

extension ReceiptTokensX on BuildContext {
  ReceiptTokens get tokens {
    final theme = Theme.of(this);
    return theme.extension<ReceiptTokens>() ??
        (theme.brightness == Brightness.dark
            ? ReceiptTokens.dark
            : ReceiptTokens.light);
  }
}

class ReceiptMark extends StatelessWidget {
  const ReceiptMark({super.key, required this.size});
  final double size;

  @override
  Widget build(BuildContext context) => CustomPaint(
    size: Size.square(size),
    painter: _ReceiptPainter(Theme.of(context).colorScheme),
  );
}

class _ReceiptPainter extends CustomPainter {
  const _ReceiptPainter(this.scheme);
  final ColorScheme scheme;

  @override
  void paint(Canvas canvas, Size size) {
    canvas.scale(size.width / 128);
    final ink = Paint()..color = scheme.primary;
    canvas.drawRRect(
      RRect.fromRectAndRadius(
        const Rect.fromLTWH(0, 0, 128, 128),
        const Radius.circular(30),
      ),
      ink,
    );
    final paper = Path()
      ..moveTo(30, 106)
      ..lineTo(30, 31)
      ..quadraticBezierTo(30, 21, 40, 21)
      ..lineTo(88, 21)
      ..quadraticBezierTo(98, 21, 98, 31)
      ..lineTo(98, 106)
      ..lineTo(86, 98)
      ..lineTo(75, 106)
      ..lineTo(64, 98)
      ..lineTo(53, 106)
      ..lineTo(42, 98)
      ..close();
    canvas.drawPath(paper, Paint()..color = scheme.onPrimary);
    final marks = Path()
      ..moveTo(46, 40)
      ..lineTo(82, 40)
      ..moveTo(46, 55)
      ..lineTo(63, 55)
      ..moveTo(46, 74)
      ..lineTo(57, 85)
      ..lineTo(82, 61);
    canvas.drawPath(
      marks,
      ink
        ..style = PaintingStyle.stroke
        ..strokeWidth = 8
        ..strokeCap = StrokeCap.round
        ..strokeJoin = StrokeJoin.round,
    );
  }

  @override
  bool shouldRepaint(_ReceiptPainter oldDelegate) =>
      oldDelegate.scheme != scheme;
}

abstract final class AppPalette {
  static const accent = Color(0xFF131313);
  static const accentDark = Color(0xFFf5f5f5);
  static const lightCanvas = Color(0xFFf5f5f5);
  static const darkCanvas = Color(0xFF080808);
  static const cameraAccent = accentDark;

  static Color muted(BuildContext context) =>
      Theme.of(context).colorScheme.onSurfaceVariant;

  static Color warningSurface(BuildContext context) =>
      context.tokens.warningSoft;

  static Color errorSurface(BuildContext context) =>
      Theme.of(context).colorScheme.errorContainer;
}

const _lightScheme = ColorScheme(
  brightness: Brightness.light,
  primary: AppPalette.accent,
  onPrimary: Color(0xFFFFFFFF),
  primaryContainer: Color(0xFFe8e8e8),
  onPrimaryContainer: Color(0xFF111111),
  secondary: Color(0xFF404040),
  onSecondary: Color(0xFFFFFFFF),
  secondaryContainer: Color(0xFFebebeb),
  onSecondaryContainer: Color(0xFF323232),
  tertiary: Color(0xFF353535),
  onTertiary: Color(0xFFFFFFFF),
  tertiaryContainer: Color(0xFFededed),
  onTertiaryContainer: Color(0xFF252525),
  error: Color(0xFFB42318),
  onError: Color(0xFFFFFFFF),
  errorContainer: Color(0xFFFDECEA),
  onErrorContainer: Color(0xFF7A1A12),
  surface: AppPalette.lightCanvas,
  onSurface: Color(0xFF141414),
  onSurfaceVariant: Color(0xFF555555),
  surfaceContainerLowest: Color(0xFFFFFFFF),
  surfaceContainerLow: Color(0xFFFFFFFF),
  surfaceContainer: Color(0xFFefefef),
  surfaceContainerHigh: Color(0xFFe5e5e5),
  surfaceContainerHighest: Color(0xFFdddddd),
  outline: Color(0xFFcacaca),
  outlineVariant: Color(0xFFe3e3e3),
  inverseSurface: Color(0xFF141414),
  onInverseSurface: Color(0xFFf6f6f6),
  inversePrimary: AppPalette.accentDark,
  scrim: Color(0xFF101010),
  surfaceTint: Colors.transparent,
);

const _darkScheme = ColorScheme(
  brightness: Brightness.dark,
  primary: AppPalette.accentDark,
  onPrimary: Color(0xFF101010),
  primaryContainer: Color(0xFF353535),
  onPrimaryContainer: Color(0xFFffffff),
  secondary: Color(0xFFcbcbcb),
  onSecondary: Color(0xFF131313),
  secondaryContainer: Color(0xFF323232),
  onSecondaryContainer: Color(0xFFf3f3f3),
  tertiary: Color(0xFFeeeeee),
  onTertiary: Color(0xFF141414),
  tertiaryContainer: Color(0xFF303030),
  onTertiaryContainer: Color(0xFFefefef),
  error: Color(0xFFF87171),
  onError: Color(0xFF2D0A0A),
  errorContainer: Color(0xFF331A1A),
  onErrorContainer: Color(0xFFFECACA),
  surface: AppPalette.darkCanvas,
  onSurface: Color(0xFFf6f6f6),
  onSurfaceVariant: Color(0xFFbababa),
  surfaceContainerLowest: Color(0xFF191919),
  surfaceContainerLow: Color(0xFF191919),
  surfaceContainer: Color(0xFF242424),
  surfaceContainerHigh: Color(0xFF303030),
  surfaceContainerHighest: Color(0xFF393939),
  outline: Color(0xFF525252),
  outlineVariant: Color(0xFF333333),
  inverseSurface: Color(0xFFf6f6f6),
  onInverseSurface: Color(0xFF141414),
  inversePrimary: AppPalette.accent,
  scrim: Color(0xFF000000),
  surfaceTint: Colors.transparent,
);

BoxShadow receiptShadow(Brightness brightness, {bool strong = false}) {
  final dark = brightness == Brightness.dark;
  return BoxShadow(
    color: (dark ? Colors.black : const Color(0xFF000000)).withValues(
      alpha: strong ? (dark ? .70 : .28) : (dark ? .55 : .12),
    ),
    blurRadius: strong ? 48 : 16,
    offset: Offset(0, strong ? 24 : 8),
    spreadRadius: strong ? -12 : -4,
  );
}

ThemeData receiptTheme(Brightness brightness) {
  final dark = brightness == Brightness.dark;
  final scheme = dark ? _darkScheme : _lightScheme;
  final tokens = dark ? ReceiptTokens.dark : ReceiptTokens.light;
  final surface = scheme.surfaceContainerLowest;
  const radius = BorderRadius.all(Radius.circular(16));
  const dialogShape = RoundedRectangleBorder(
    borderRadius: BorderRadius.all(Radius.circular(24)),
  );
  const buttonShape = StadiumBorder();
  final outline = BorderSide(color: scheme.outline);
  final divider = BorderSide(color: scheme.outlineVariant);
  final scrim = scheme.scrim.withValues(alpha: dark ? .60 : .45);
  final shadow = receiptShadow(brightness, strong: true).color;

  TextStyle type(
    double size,
    double line,
    FontWeight weight, [
    double tracking = 0,
  ]) => TextStyle(
    fontSize: size,
    height: line / size,
    fontWeight: weight,
    letterSpacing: tracking,
    color: scheme.onSurface,
    fontFeatures: const [FontFeature.tabularFigures()],
  );

  const regular = FontWeight.w400;
  const medium = FontWeight.w500;
  const semibold = FontWeight.w600;
  const bold = FontWeight.w700;
  final material = Typography.material2021(colorScheme: scheme);
  final text = (dark ? material.white : material.black).merge(
    TextTheme(
      displaySmall: type(36, 44, bold, -.5),
      headlineLarge: type(34, 41, bold, -.85),
      headlineSmall: type(22, 28, bold, -.2),
      titleLarge: type(20, 28, semibold, -.2),
      titleMedium: type(16, 24, semibold),
      titleSmall: type(14, 20, semibold),
      bodyLarge: type(16, 24, regular),
      bodyMedium: type(14, 20, regular),
      bodySmall: type(12, 16, regular),
      labelLarge: type(14, 20, semibold),
      labelMedium: type(12, 16, medium),
      labelSmall: type(11, 16, semibold),
    ),
  );

  final supporting = text.bodySmall!.copyWith(color: tokens.text3);
  final menu = MenuStyle(
    backgroundColor: WidgetStatePropertyAll(surface),
    surfaceTintColor: const WidgetStatePropertyAll(Colors.transparent),
    shape: const WidgetStatePropertyAll(dialogShape),
    elevation: const WidgetStatePropertyAll(2),
  );
  return ThemeData(
    useMaterial3: true,
    brightness: brightness,
    colorScheme: scheme,
    scaffoldBackgroundColor: scheme.surface,
    extensions: [tokens],
    textTheme: text,
    visualDensity: VisualDensity.standard,
    materialTapTargetSize: MaterialTapTargetSize.padded,
    focusColor: scheme.primary.withValues(alpha: .12),
    appBarTheme: AppBarTheme(
      backgroundColor: surface,
      foregroundColor: scheme.onSurface,
      surfaceTintColor: Colors.transparent,
      systemOverlayStyle: systemBars(brightness),
      elevation: 0,
      scrolledUnderElevation: 0,
      shape: Border(bottom: divider),
      centerTitle: false,
      toolbarHeight: 64,
      titleTextStyle: text.titleLarge,
    ),
    cardTheme: CardThemeData(
      color: surface,
      surfaceTintColor: Colors.transparent,
      elevation: 0,
      margin: EdgeInsets.zero,
      shape: RoundedRectangleBorder(borderRadius: radius, side: divider),
      clipBehavior: Clip.antiAlias,
    ),
    inputDecorationTheme: InputDecorationTheme(
      filled: true,
      fillColor: surface,
      border: OutlineInputBorder(borderRadius: radius, borderSide: outline),
      enabledBorder: OutlineInputBorder(
        borderRadius: radius,
        borderSide: outline,
      ),
      focusedBorder: OutlineInputBorder(
        borderRadius: radius,
        borderSide: BorderSide(color: scheme.primary, width: 2),
      ),
      errorBorder: OutlineInputBorder(
        borderRadius: radius,
        borderSide: BorderSide(color: scheme.error),
      ),
      focusedErrorBorder: OutlineInputBorder(
        borderRadius: radius,
        borderSide: BorderSide(color: scheme.error, width: 2),
      ),
      disabledBorder: OutlineInputBorder(
        borderRadius: radius,
        borderSide: divider,
      ),
      contentPadding: const EdgeInsets.symmetric(
        horizontal: Space.lg,
        vertical: Space.lg,
      ),
      labelStyle: text.bodyLarge!.copyWith(color: scheme.onSurfaceVariant),
      floatingLabelStyle: text.bodyLarge!.copyWith(color: scheme.primary),
      hintStyle: supporting,
      helperStyle: supporting,
      errorStyle: supporting.copyWith(color: scheme.error),
    ),
    dropdownMenuTheme: DropdownMenuThemeData(menuStyle: menu),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        minimumSize: const Size(48, 48),
        padding: const EdgeInsets.symmetric(horizontal: Space.xl),
        textStyle: text.labelLarge,
        shape: buttonShape,
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
        minimumSize: const Size(48, 48),
        foregroundColor: scheme.onSurface,
        textStyle: text.labelLarge,
        side: outline,
        shape: buttonShape,
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(
        minimumSize: const Size(48, 40),
        textStyle: text.labelLarge,
        shape: buttonShape,
      ),
    ),
    iconButtonTheme: const IconButtonThemeData(
      style: ButtonStyle(minimumSize: WidgetStatePropertyAll(Size(48, 48))),
    ),
    chipTheme: ChipThemeData(
      backgroundColor: surface,
      selectedColor: scheme.primaryContainer,
      secondarySelectedColor: scheme.primaryContainer,
      labelStyle: text.labelMedium!.copyWith(
        fontSize: 13,
        color: scheme.onSurfaceVariant,
      ),
      secondaryLabelStyle: text.labelMedium!.copyWith(
        fontSize: 13,
        color: scheme.onPrimaryContainer,
        fontWeight: semibold,
      ),
      padding: const EdgeInsets.symmetric(horizontal: Space.md),
      labelPadding: EdgeInsets.zero,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.all(Radius.circular(8)),
      ),
      side: outline,
      showCheckmark: false,
      iconTheme: IconThemeData(size: 16, color: scheme.onSurfaceVariant),
      surfaceTintColor: Colors.transparent,
    ),
    segmentedButtonTheme: SegmentedButtonThemeData(
      style: ButtonStyle(
        shape: const WidgetStatePropertyAll(StadiumBorder()),
        side: WidgetStatePropertyAll(outline),
        minimumSize: const WidgetStatePropertyAll(Size(0, 40)),
        backgroundColor: WidgetStateProperty.resolveWith(
          (states) => states.contains(WidgetState.selected)
              ? scheme.primaryContainer
              : surface,
        ),
        foregroundColor: WidgetStateProperty.resolveWith(
          (states) => states.contains(WidgetState.selected)
              ? scheme.onPrimaryContainer
              : scheme.onSurfaceVariant,
        ),
      ),
    ),
    checkboxTheme: CheckboxThemeData(
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.all(Radius.circular(4)),
      ),
      side: BorderSide(color: scheme.onSurfaceVariant, width: 2),
    ),
    dialogTheme: DialogThemeData(
      backgroundColor: surface,
      surfaceTintColor: Colors.transparent,
      barrierColor: scrim,
      shadowColor: shadow,
      shape: dialogShape,
      elevation: 6,
      titleTextStyle: text.titleLarge,
      contentTextStyle: text.bodyMedium!.copyWith(
        color: scheme.onSurfaceVariant,
      ),
      actionsPadding: const EdgeInsets.fromLTRB(24, 0, 24, 20),
      insetPadding: const EdgeInsets.symmetric(horizontal: 20, vertical: 24),
    ),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: surface,
      surfaceTintColor: Colors.transparent,
      modalBarrierColor: scrim,
      showDragHandle: true,
      dragHandleColor: scheme.outline,
      dragHandleSize: const Size(32, 4),
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(16)),
      ),
    ),
    snackBarTheme: SnackBarThemeData(
      behavior: SnackBarBehavior.floating,
      backgroundColor: scheme.inverseSurface,
      contentTextStyle: text.bodyMedium!.copyWith(
        color: scheme.onInverseSurface,
      ),
      actionTextColor: scheme.inversePrimary,
      closeIconColor: scheme.onInverseSurface,
      shape: dialogShape,
      insetPadding: const EdgeInsets.fromLTRB(16, 0, 16, 88),
      elevation: 3,
    ),
    navigationDrawerTheme: NavigationDrawerThemeData(
      backgroundColor: surface,
      surfaceTintColor: Colors.transparent,
      elevation: 1,
      shadowColor: shadow,
      tileHeight: 52,
      indicatorColor: scheme.primary,
      indicatorShape: const StadiumBorder(),
      labelTextStyle: WidgetStateProperty.resolveWith((states) {
        final selected = states.contains(WidgetState.selected);
        return text.labelLarge!.copyWith(
          color: selected ? scheme.onPrimary : scheme.onSurfaceVariant,
          fontWeight: selected ? semibold : medium,
        );
      }),
      iconTheme: WidgetStateProperty.resolveWith(
        (states) => IconThemeData(
          size: 24,
          color: states.contains(WidgetState.selected)
              ? scheme.onPrimary
              : scheme.onSurfaceVariant,
        ),
      ),
    ),
    dividerTheme: DividerThemeData(
      color: scheme.outlineVariant,
      thickness: 1,
      space: 1,
    ),
    listTileTheme: ListTileThemeData(
      contentPadding: const EdgeInsets.symmetric(horizontal: Space.lg),
      iconColor: scheme.onSurfaceVariant,
      titleTextStyle: text.bodyLarge,
      subtitleTextStyle: text.bodySmall!.copyWith(
        color: scheme.onSurfaceVariant,
      ),
      minVerticalPadding: Space.sm,
    ),
    progressIndicatorTheme: ProgressIndicatorThemeData(
      color: scheme.primary,
      linearTrackColor: scheme.primaryContainer,
      circularTrackColor: Colors.transparent,
      linearMinHeight: 3,
    ),
    popupMenuTheme: PopupMenuThemeData(
      color: surface,
      surfaceTintColor: Colors.transparent,
      elevation: 2,
      shape: dialogShape,
    ),
    menuTheme: MenuThemeData(style: menu),
    expansionTileTheme: ExpansionTileThemeData(
      shape: const Border(),
      collapsedShape: const Border(),
      tilePadding: const EdgeInsets.symmetric(horizontal: Space.lg),
      childrenPadding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
      iconColor: scheme.onSurfaceVariant,
      collapsedIconColor: scheme.onSurfaceVariant,
    ),
    tooltipTheme: TooltipThemeData(
      decoration: BoxDecoration(
        color: scheme.inverseSurface,
        borderRadius: BorderRadius.circular(8),
      ),
      textStyle: text.bodySmall!.copyWith(color: scheme.onInverseSurface),
    ),
  );
}

SystemUiOverlayStyle systemBars(Brightness brightness) {
  final dark = brightness == Brightness.dark;
  return SystemUiOverlayStyle(
    statusBarColor: Colors.transparent,
    systemNavigationBarColor: Colors.transparent,
    systemNavigationBarDividerColor: Colors.transparent,
    systemNavigationBarContrastEnforced: false,
    statusBarIconBrightness: dark ? Brightness.light : Brightness.dark,
    statusBarBrightness: dark ? Brightness.dark : Brightness.light,
    systemNavigationBarIconBrightness: dark
        ? Brightness.light
        : Brightness.dark,
  );
}

/// Blurred chrome is reserved for bars that float above scrolling content.
class FrostedBar extends StatelessWidget {
  const FrostedBar({super.key, required this.child, this.radius});
  final Widget child;
  final BorderRadius? radius;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final scheme = theme.colorScheme;
    final contrast = MediaQuery.highContrastOf(context);
    final fill = theme.brightness == Brightness.dark
        ? scheme.surfaceContainer
        : scheme.surfaceContainerLowest;
    final edge = BorderSide(color: scheme.outlineVariant);
    final body = DecoratedBox(
      decoration: BoxDecoration(
        color: fill.withValues(alpha: contrast ? 1 : .78),
        borderRadius: radius,
        border: radius == null
            ? Border(bottom: edge)
            : Border.fromBorderSide(edge),
      ),
      child: Material(type: MaterialType.transparency, child: child),
    );
    final surface = contrast
        ? body
        : BackdropFilter(
            filter: ImageFilter.blur(sigmaX: 26, sigmaY: 26),
            child: body,
          );
    if (radius == null) return ClipRect(child: surface);
    return DecoratedBox(
      decoration: BoxDecoration(
        borderRadius: radius,
        boxShadow: [receiptShadow(theme.brightness)],
      ),
      child: ClipRRect(borderRadius: radius!, child: surface),
    );
  }
}

class PageHeading extends StatelessWidget {
  const PageHeading({
    super.key,
    required this.title,
    required this.subtitle,
    this.trailing,
    this.status,
    this.statusColor,
  });

  final String title, subtitle;
  final String? status;
  final Color? statusColor;
  final Widget? trailing;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(20, 12, 12, 16),
    child: Row(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(title, style: Theme.of(context).textTheme.headlineLarge),
              const SizedBox(height: 2),
              Text.rich(
                TextSpan(
                  text: subtitle,
                  children: [
                    if (status != null)
                      TextSpan(
                        text: '\n$status',
                        style: Theme.of(context).textTheme.bodySmall
                            ?.copyWith(color: statusColor),
                      ),
                  ],
                ),
                style: Theme.of(context).textTheme.bodyMedium
                    ?.copyWith(color: AppPalette.muted(context)),
              ),
            ],
          ),
        ),
        ?trailing,
      ],
    ),
  );
}

class AppearancePicker extends StatelessWidget {
  const AppearancePicker({
    super.key,
    required this.appearance,
    required this.onError,
  });

  final Appearance appearance;
  final void Function(Object) onError;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Row(
      children: [
        for (final (mode, icon, label) in [
          (
            ThemeMode.system,
            Icons.brightness_auto_outlined,
            context.tr("跟随系统"),
          ),
          (ThemeMode.light, Icons.light_mode_outlined, context.tr("浅色")),
          (ThemeMode.dark, Icons.dark_mode_outlined, context.tr("深色")),
        ])
          Expanded(
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: Space.xs),
              child: Semantics(
                selected: appearance.mode == mode,
                child: AnimatedContainer(
                  duration: MediaQuery.disableAnimationsOf(context)
                      ? Duration.zero
                      : Motion.base,
                  curve: Motion.standard,
                  decoration: BoxDecoration(
                    color: appearance.mode == mode
                        ? scheme.primaryContainer
                        : scheme.surfaceContainerLowest,
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(
                      color: appearance.mode == mode
                          ? scheme.primary
                          : scheme.outlineVariant,
                      width: appearance.mode == mode ? 2 : 1,
                    ),
                  ),
                  child: Material(
                    type: MaterialType.transparency,
                    child: InkWell(
                      borderRadius: BorderRadius.circular(16),
                      onTap: () async {
                        try {
                          await appearance.setMode(mode);
                        } catch (e) {
                          onError(e);
                        }
                      },
                      child: ConstrainedBox(
                        constraints: const BoxConstraints(minHeight: 72),
                        child: Padding(
                          padding: const EdgeInsets.symmetric(
                            horizontal: Space.xs,
                            vertical: Space.sm,
                          ),
                          child: Column(
                            mainAxisAlignment: MainAxisAlignment.center,
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Icon(
                                icon,
                                size: 24,
                                color: appearance.mode == mode
                                    ? scheme.onPrimaryContainer
                                    : scheme.onSurfaceVariant,
                              ),
                              const SizedBox(height: Space.xs),
                              Text(
                                label,
                                textAlign: TextAlign.center,
                                style: Theme.of(context).textTheme.labelMedium
                                    ?.copyWith(
                                      color: appearance.mode == mode
                                          ? scheme.onPrimaryContainer
                                          : scheme.onSurface,
                                      fontWeight: FontWeight.w600,
                                    ),
                              ),
                            ],
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
              ),
            ),
          ),
      ],
    );
  }
}
