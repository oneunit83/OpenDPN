import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:intl/intl.dart' as intl;

import 'app_localizations_en.dart';
import 'app_localizations_ru.dart';
import 'app_localizations_zh.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of AppLocalizations
/// returned by `AppLocalizations.of(context)`.
///
/// Applications need to include `AppLocalizations.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'l10n/app_localizations.dart';
///
/// return MaterialApp(
///   localizationsDelegates: AppLocalizations.localizationsDelegates,
///   supportedLocales: AppLocalizations.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the AppLocalizations.supportedLocales
/// property.
abstract class AppLocalizations {
  AppLocalizations(String locale)
      : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static AppLocalizations? of(BuildContext context) {
    return Localizations.of<AppLocalizations>(context, AppLocalizations);
  }

  static const LocalizationsDelegate<AppLocalizations> delegate =
      _AppLocalizationsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegate, GlobalCupertinoLocalizations.delegate,
  /// and GlobalWidgetsLocalizations.delegate.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates =
      <LocalizationsDelegate<dynamic>>[
    delegate,
    GlobalMaterialLocalizations.delegate,
    GlobalCupertinoLocalizations.delegate,
    GlobalWidgetsLocalizations.delegate,
  ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[
    Locale('en'),
    Locale('ru'),
    Locale('zh')
  ];

  /// No description provided for @appTitle.
  ///
  /// In en, this message translates to:
  /// **'OpenDPN'**
  String get appTitle;

  /// No description provided for @homeTitle.
  ///
  /// In en, this message translates to:
  /// **'Dashboard'**
  String get homeTitle;

  /// No description provided for @settingsTitle.
  ///
  /// In en, this message translates to:
  /// **'Settings'**
  String get settingsTitle;

  /// No description provided for @protocolsTitle.
  ///
  /// In en, this message translates to:
  /// **'Protocols'**
  String get protocolsTitle;

  /// No description provided for @torTitle.
  ///
  /// In en, this message translates to:
  /// **'Tor (Onion)'**
  String get torTitle;

  /// No description provided for @i2pTitle.
  ///
  /// In en, this message translates to:
  /// **'I2P'**
  String get i2pTitle;

  /// No description provided for @mtprotoTitle.
  ///
  /// In en, this message translates to:
  /// **'MTProto Proxy'**
  String get mtprotoTitle;

  /// No description provided for @p2pTitle.
  ///
  /// In en, this message translates to:
  /// **'P2P Overlay'**
  String get p2pTitle;

  /// No description provided for @dnsMode.
  ///
  /// In en, this message translates to:
  /// **'DNS Mode'**
  String get dnsMode;

  /// No description provided for @dnsPlain.
  ///
  /// In en, this message translates to:
  /// **'Plain DNS'**
  String get dnsPlain;

  /// No description provided for @dnsDoh.
  ///
  /// In en, this message translates to:
  /// **'DNS over HTTPS'**
  String get dnsDoh;

  /// No description provided for @dnsDot.
  ///
  /// In en, this message translates to:
  /// **'DNS over TLS'**
  String get dnsDot;

  /// No description provided for @socksProxy.
  ///
  /// In en, this message translates to:
  /// **'SOCKS5 Proxy'**
  String get socksProxy;

  /// No description provided for @startSocks.
  ///
  /// In en, this message translates to:
  /// **'Start SOCKS5'**
  String get startSocks;

  /// No description provided for @stopSocks.
  ///
  /// In en, this message translates to:
  /// **'Stop SOCKS5'**
  String get stopSocks;

  /// No description provided for @scanNetwork.
  ///
  /// In en, this message translates to:
  /// **'Scan Network'**
  String get scanNetwork;

  /// No description provided for @scanning.
  ///
  /// In en, this message translates to:
  /// **'Scanning...'**
  String get scanning;

  /// No description provided for @nodesFound.
  ///
  /// In en, this message translates to:
  /// **'Nodes found'**
  String get nodesFound;

  /// No description provided for @protocols.
  ///
  /// In en, this message translates to:
  /// **'Protocols'**
  String get protocols;

  /// No description provided for @protocolTor.
  ///
  /// In en, this message translates to:
  /// **'Tor (Onion)'**
  String get protocolTor;

  /// No description provided for @protocolI2P.
  ///
  /// In en, this message translates to:
  /// **'I2P'**
  String get protocolI2P;

  /// No description provided for @protocolMTProto.
  ///
  /// In en, this message translates to:
  /// **'MTProto Proxy'**
  String get protocolMTProto;

  /// No description provided for @protocolP2P.
  ///
  /// In en, this message translates to:
  /// **'P2P Overlay'**
  String get protocolP2P;

  /// No description provided for @statusActive.
  ///
  /// In en, this message translates to:
  /// **'Active'**
  String get statusActive;

  /// No description provided for @statusInactive.
  ///
  /// In en, this message translates to:
  /// **'Inactive'**
  String get statusInactive;

  /// No description provided for @statusConnecting.
  ///
  /// In en, this message translates to:
  /// **'Connecting...'**
  String get statusConnecting;

  /// No description provided for @latency.
  ///
  /// In en, this message translates to:
  /// **'Latency'**
  String get latency;

  /// No description provided for @language.
  ///
  /// In en, this message translates to:
  /// **'Language'**
  String get language;

  /// No description provided for @save.
  ///
  /// In en, this message translates to:
  /// **'Save'**
  String get save;

  /// No description provided for @cancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get cancel;

  /// No description provided for @advancedSettings.
  ///
  /// In en, this message translates to:
  /// **'Advanced Settings'**
  String get advancedSettings;

  /// No description provided for @blockchainNode.
  ///
  /// In en, this message translates to:
  /// **'Blockchain Node ID'**
  String get blockchainNode;

  /// No description provided for @encryption.
  ///
  /// In en, this message translates to:
  /// **'Encryption'**
  String get encryption;

  /// No description provided for @pqCrypto.
  ///
  /// In en, this message translates to:
  /// **'Post-Quantum Crypto'**
  String get pqCrypto;

  /// No description provided for @circuitPadding.
  ///
  /// In en, this message translates to:
  /// **'Circuit Padding'**
  String get circuitPadding;

  /// No description provided for @killSwitch.
  ///
  /// In en, this message translates to:
  /// **'Kill Switch'**
  String get killSwitch;

  /// No description provided for @about.
  ///
  /// In en, this message translates to:
  /// **'About'**
  String get about;

  /// No description provided for @version.
  ///
  /// In en, this message translates to:
  /// **'Version 1.0.0'**
  String get version;

  /// No description provided for @welcome.
  ///
  /// In en, this message translates to:
  /// **'Welcome to OpenDPN'**
  String get welcome;

  /// No description provided for @connect.
  ///
  /// In en, this message translates to:
  /// **'Connect'**
  String get connect;

  /// No description provided for @disconnect.
  ///
  /// In en, this message translates to:
  /// **'Disconnect'**
  String get disconnect;

  /// No description provided for @addProxy.
  ///
  /// In en, this message translates to:
  /// **'Add Proxy'**
  String get addProxy;

  /// No description provided for @proxyHost.
  ///
  /// In en, this message translates to:
  /// **'Host'**
  String get proxyHost;

  /// No description provided for @proxyPort.
  ///
  /// In en, this message translates to:
  /// **'Port'**
  String get proxyPort;

  /// No description provided for @proxySecret.
  ///
  /// In en, this message translates to:
  /// **'Secret'**
  String get proxySecret;

  /// No description provided for @bootstrapNode.
  ///
  /// In en, this message translates to:
  /// **'Bootstrap Node'**
  String get bootstrapNode;

  /// No description provided for @peers.
  ///
  /// In en, this message translates to:
  /// **'Peers'**
  String get peers;

  /// No description provided for @identity.
  ///
  /// In en, this message translates to:
  /// **'Identity'**
  String get identity;

  /// No description provided for @generate.
  ///
  /// In en, this message translates to:
  /// **'Generate'**
  String get generate;

  /// No description provided for @sign.
  ///
  /// In en, this message translates to:
  /// **'Sign'**
  String get sign;

  /// No description provided for @pqKem.
  ///
  /// In en, this message translates to:
  /// **'PQ Key Exchange'**
  String get pqKem;
}

class _AppLocalizationsDelegate
    extends LocalizationsDelegate<AppLocalizations> {
  const _AppLocalizationsDelegate();

  @override
  Future<AppLocalizations> load(Locale locale) {
    return SynchronousFuture<AppLocalizations>(lookupAppLocalizations(locale));
  }

  @override
  bool isSupported(Locale locale) =>
      <String>['en', 'ru', 'zh'].contains(locale.languageCode);

  @override
  bool shouldReload(_AppLocalizationsDelegate old) => false;
}

AppLocalizations lookupAppLocalizations(Locale locale) {
  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'en':
      return AppLocalizationsEn();
    case 'ru':
      return AppLocalizationsRu();
    case 'zh':
      return AppLocalizationsZh();
  }

  throw FlutterError(
      'AppLocalizations.delegate failed to load unsupported locale "$locale". This is likely '
      'an issue with the localizations generation tool. Please file an issue '
      'on GitHub with a reproducible sample app and the gen-l10n configuration '
      'that was used.');
}
