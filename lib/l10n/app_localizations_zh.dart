// ignore: unused_import
import 'package:intl/intl.dart' as intl;
import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Chinese (`zh`).
class AppLocalizationsZh extends AppLocalizations {
  AppLocalizationsZh([String locale = 'zh']) : super(locale);

  @override
  String get appTitle => 'OpenDPN';

  @override
  String get homeTitle => '仪表板';

  @override
  String get settingsTitle => '设置';

  @override
  String get protocolsTitle => '协议';

  @override
  String get torTitle => 'Tor (洋葱)';

  @override
  String get i2pTitle => 'I2P';

  @override
  String get mtprotoTitle => 'MTProto代理';

  @override
  String get p2pTitle => 'P2P覆盖网络';

  @override
  String get dnsMode => 'DNS模式';

  @override
  String get dnsPlain => '普通DNS';

  @override
  String get dnsDoh => 'DNS over HTTPS';

  @override
  String get dnsDot => 'DNS over TLS';

  @override
  String get socksProxy => 'SOCKS5代理';

  @override
  String get startSocks => '启动SOCKS5';

  @override
  String get stopSocks => '停止SOCKS5';

  @override
  String get scanNetwork => '扫描网络';

  @override
  String get scanning => '扫描中...';

  @override
  String get nodesFound => '发现节点';

  @override
  String get protocols => '协议';

  @override
  String get protocolTor => 'Tor (洋葱)';

  @override
  String get protocolI2P => 'I2P';

  @override
  String get protocolMTProto => 'MTProto代理';

  @override
  String get protocolP2P => 'P2P覆盖网络';

  @override
  String get statusActive => '活跃';

  @override
  String get statusInactive => '非活跃';

  @override
  String get statusConnecting => '连接中...';

  @override
  String get latency => '延迟';

  @override
  String get language => '语言';

  @override
  String get save => '保存';

  @override
  String get cancel => '取消';

  @override
  String get advancedSettings => '高级设置';

  @override
  String get blockchainNode => '区块链节点ID';

  @override
  String get encryption => '加密';

  @override
  String get pqCrypto => '后量子加密';

  @override
  String get circuitPadding => '电路填充';

  @override
  String get killSwitch => '紧急停止开关';

  @override
  String get about => '关于';

  @override
  String get version => '版本 1.0.0';

  @override
  String get welcome => '欢迎使用OpenDPN';

  @override
  String get connect => '连接';

  @override
  String get disconnect => '断开';

  @override
  String get addProxy => '添加代理';

  @override
  String get proxyHost => '主机';

  @override
  String get proxyPort => '端口';

  @override
  String get proxySecret => '密钥';

  @override
  String get bootstrapNode => '引导节点';

  @override
  String get peers => '节点';

  @override
  String get identity => '身份';

  @override
  String get generate => '生成';

  @override
  String get sign => '签名';

  @override
  String get pqKem => 'PQ密钥交换';
}
