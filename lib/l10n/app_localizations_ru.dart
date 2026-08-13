// ignore: unused_import
import 'package:intl/intl.dart' as intl;
import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Russian (`ru`).
class AppLocalizationsRu extends AppLocalizations {
  AppLocalizationsRu([String locale = 'ru']) : super(locale);

  @override
  String get appTitle => 'OpenDPN';

  @override
  String get homeTitle => 'Панель управления';

  @override
  String get settingsTitle => 'Настройки';

  @override
  String get protocolsTitle => 'Протоколы';

  @override
  String get torTitle => 'Tor (Onion)';

  @override
  String get i2pTitle => 'I2P';

  @override
  String get mtprotoTitle => 'MTProto Proxy';

  @override
  String get p2pTitle => 'P2P Overlay';

  @override
  String get dnsMode => 'Режим DNS';

  @override
  String get dnsPlain => 'Обычный DNS';

  @override
  String get dnsDoh => 'DNS через HTTPS';

  @override
  String get dnsDot => 'DNS через TLS';

  @override
  String get socksProxy => 'SOCKS5 прокси';

  @override
  String get startSocks => 'Запустить SOCKS5';

  @override
  String get stopSocks => 'Остановить SOCKS5';

  @override
  String get scanNetwork => 'Сканировать сеть';

  @override
  String get scanning => 'Сканирование...';

  @override
  String get nodesFound => 'Найдено узлов';

  @override
  String get protocols => 'Протоколы';

  @override
  String get protocolTor => 'Tor (Onion)';

  @override
  String get protocolI2P => 'I2P';

  @override
  String get protocolMTProto => 'MTProto Proxy';

  @override
  String get protocolP2P => 'P2P Overlay';

  @override
  String get statusActive => 'Активен';

  @override
  String get statusInactive => 'Неактивен';

  @override
  String get statusConnecting => 'Подключение...';

  @override
  String get latency => 'Задержка';

  @override
  String get language => 'Язык';

  @override
  String get save => 'Сохранить';

  @override
  String get cancel => 'Отмена';

  @override
  String get advancedSettings => 'Расширенные настройки';

  @override
  String get blockchainNode => 'ID узла блокчейна';

  @override
  String get encryption => 'Шифрование';

  @override
  String get pqCrypto => 'Постквантовая криптография';

  @override
  String get circuitPadding => 'Заполнение цепочек';

  @override
  String get killSwitch => 'Кнопка аварийной остановки';

  @override
  String get about => 'О программе';

  @override
  String get version => 'Версия 1.0.0';

  @override
  String get welcome => 'Добро пожаловать в OpenDPN';

  @override
  String get connect => 'Подключить';

  @override
  String get disconnect => 'Отключить';

  @override
  String get addProxy => 'Добавить прокси';

  @override
  String get proxyHost => 'Хост';

  @override
  String get proxyPort => 'Порт';

  @override
  String get proxySecret => 'Секрет';

  @override
  String get bootstrapNode => 'Bootstrap-узел';

  @override
  String get peers => 'Пиры';

  @override
  String get identity => 'Идентичность';

  @override
  String get generate => 'Сгенерировать';

  @override
  String get sign => 'Подписать';

  @override
  String get pqKem => 'PQ обмен ключами';
}
