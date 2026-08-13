// ignore: unused_import
import 'package:intl/intl.dart' as intl;
import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class AppLocalizationsEn extends AppLocalizations {
  AppLocalizationsEn([String locale = 'en']) : super(locale);

  @override
  String get appTitle => 'OpenDPN';

  @override
  String get homeTitle => 'Dashboard';

  @override
  String get settingsTitle => 'Settings';

  @override
  String get protocolsTitle => 'Protocols';

  @override
  String get torTitle => 'Tor (Onion)';

  @override
  String get i2pTitle => 'I2P';

  @override
  String get mtprotoTitle => 'MTProto Proxy';

  @override
  String get p2pTitle => 'P2P Overlay';

  @override
  String get dnsMode => 'DNS Mode';

  @override
  String get dnsPlain => 'Plain DNS';

  @override
  String get dnsDoh => 'DNS over HTTPS';

  @override
  String get dnsDot => 'DNS over TLS';

  @override
  String get socksProxy => 'SOCKS5 Proxy';

  @override
  String get startSocks => 'Start SOCKS5';

  @override
  String get stopSocks => 'Stop SOCKS5';

  @override
  String get scanNetwork => 'Scan Network';

  @override
  String get scanning => 'Scanning...';

  @override
  String get nodesFound => 'Nodes found';

  @override
  String get protocols => 'Protocols';

  @override
  String get protocolTor => 'Tor (Onion)';

  @override
  String get protocolI2P => 'I2P';

  @override
  String get protocolMTProto => 'MTProto Proxy';

  @override
  String get protocolP2P => 'P2P Overlay';

  @override
  String get statusActive => 'Active';

  @override
  String get statusInactive => 'Inactive';

  @override
  String get statusConnecting => 'Connecting...';

  @override
  String get latency => 'Latency';

  @override
  String get language => 'Language';

  @override
  String get save => 'Save';

  @override
  String get cancel => 'Cancel';

  @override
  String get advancedSettings => 'Advanced Settings';

  @override
  String get blockchainNode => 'Blockchain Node ID';

  @override
  String get encryption => 'Encryption';

  @override
  String get pqCrypto => 'Post-Quantum Crypto';

  @override
  String get circuitPadding => 'Circuit Padding';

  @override
  String get killSwitch => 'Kill Switch';

  @override
  String get about => 'About';

  @override
  String get version => 'Version 1.0.0';

  @override
  String get welcome => 'Welcome to OpenDPN';

  @override
  String get connect => 'Connect';

  @override
  String get disconnect => 'Disconnect';

  @override
  String get addProxy => 'Add Proxy';

  @override
  String get proxyHost => 'Host';

  @override
  String get proxyPort => 'Port';

  @override
  String get proxySecret => 'Secret';

  @override
  String get bootstrapNode => 'Bootstrap Node';

  @override
  String get peers => 'Peers';

  @override
  String get identity => 'Identity';

  @override
  String get generate => 'Generate';

  @override
  String get sign => 'Sign';

  @override
  String get pqKem => 'PQ Key Exchange';
}
