import 'dart:async';
import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:flutter_gen/gen_l10n/app_localizations.dart';
import '../services/rust_bridge.dart';
import '../widgets/protocol_card.dart';

class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  Map<String, dynamic> _status = {};
  List<dynamic> _scanResults = [];
  bool _socksRunning = false;
  bool _scanning = false;
  Timer? _timer;

  @override
  void initState() {
    super.initState();
    _init();
    _timer = Timer.periodic(const Duration(seconds: 2), (_) => _refresh());
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  void _init() {
    final cfg = jsonEncode({'dns_mode': 'doh', 'generate_identity': true});
    RustBridge.init(cfg);
    _refresh();
  }

  void _refresh() {
    try {
      final s = jsonDecode(RustBridge.getStatus());
      if (mounted) setState(() => _status = s);
    } catch (_) {}
  }

  void _toggleSocks() {
    if (!_socksRunning) {
      RustBridge.startSocks('127.0.0.1', 1080);
      setState(() => _socksRunning = true);
    } else {
      setState(() => _socksRunning = false);
    }
  }

  Future<void> _scan() async {
    setState(() => _scanning = true);
    RustBridge.startScan();
    await Future.delayed(const Duration(seconds: 5));
    final r = jsonDecode(RustBridge.getScanResults());
    setState(() {
      _scanResults = r;
      _scanning = false;
    });
  }

  void _setDNS(String mode) {
    final m = {'plain': 0, 'doh': 1, 'dot': 2};
    RustBridge.setDNS(m[mode] ?? 1);
    _refresh();
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context)!;
    final theme = Theme.of(context);
    final protos = _status['protocols'] as Map<String, dynamic>? ?? {};

    return Scaffold(
      appBar: AppBar(
        title: Text(l10n.appTitle),
        centerTitle: true,
        elevation: 0,
      ),
      body: RefreshIndicator(
        onRefresh: () async => _refresh(),
        child: ListView(
          padding: const EdgeInsets.symmetric(vertical: 8),
          children: [
            // DNS Card
            Card(
              margin: const EdgeInsets.all(12),
              child: Padding(
                padding: const EdgeInsets.all(16),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(l10n.dnsMode, style: theme.textTheme.titleMedium),
                    const SizedBox(height: 12),
                    SegmentedButton<String>(
                      segments: [
                        ButtonSegment(value: 'plain', label: Text(l10n.dnsPlain)),
                        ButtonSegment(value: 'doh', label: Text(l10n.dnsDoh)),
                        ButtonSegment(value: 'dot', label: Text(l10n.dnsDot)),
                      ],
                      selected: {_status['dns_mode'] ?? 'doh'},
                      onSelectionChanged: (s) => _setDNS(s.first),
                    ),
                  ],
                ),
              ),
            ),

            // SOCKS5
            Card(
              margin: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
              child: ListTile(
                leading: Icon(
                  _socksRunning ? Icons.check_circle : Icons.radio_button_unchecked,
                  color: _socksRunning ? Colors.green : Colors.grey,
                ),
                title: Text(l10n.socksProxy),
                subtitle: Text(_socksRunning ? '127.0.0.1:1080' : l10n.statusInactive),
                trailing: FilledButton(
                  onPressed: _toggleSocks,
                  child: Text(_socksRunning ? l10n.stopSocks : l10n.startSocks),
                ),
              ),
            ),

            // Scan
            Padding(
              padding: const EdgeInsets.all(12),
              child: FilledButton.icon(
                onPressed: _scanning ? null : _scan,
                icon: _scanning
                    ? const SizedBox(width: 18, height: 18, child: CircularProgressIndicator(strokeWidth: 2, color: Colors.white))
                    : const Icon(Icons.search),
                label: Text(_scanning ? l10n.scanning : l10n.scanNetwork),
              ),
            ),

            // Protocols Overview
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
              child: Text(l10n.protocols, style: theme.textTheme.titleLarge),
            ),

            ProtocolCard(
              name: l10n.protocolTor,
              subtitle: 'Onion Routing',
              isActive: protos['tor']?['available'] ?? false,
              latency: '${protos['tor']?['latency_ms'] ?? 0}',
              info: protos['tor']?['info'] ?? '',
            ),
            ProtocolCard(
              name: l10n.protocolI2P,
              subtitle: 'Invisible Internet Project',
              isActive: protos['i2p']?['available'] ?? false,
              latency: '${protos['i2p']?['latency_ms'] ?? 0}',
              info: protos['i2p']?['info'] ?? '',
            ),
            ProtocolCard(
              name: l10n.protocolMTProto,
              subtitle: 'Telegram Proxy',
              isActive: protos['mtproto']?['available'] ?? false,
              latency: '${protos['mtproto']?['latency_ms'] ?? 0}',
              info: protos['mtproto']?['info'] ?? '',
            ),
            ProtocolCard(
              name: l10n.protocolP2P,
              subtitle: 'WebRTC DHT Overlay',
              isActive: protos['p2p']?['available'] ?? false,
              latency: '${protos['p2p']?['latency_ms'] ?? 0}',
              info: protos['p2p']?['info'] ?? '',
            ),

            // Scan Results
            if (_scanResults.isNotEmpty) ...[
              Padding(
                padding: const EdgeInsets.all(16),
                child: Text('${l10n.nodesFound}: ${_scanResults.length}', style: theme.textTheme.titleMedium),
              ),
              ..._scanResults.map((n) => Card(
                margin: const EdgeInsets.symmetric(horizontal: 12, vertical: 2),
                child: ListTile(
                  dense: true,
                  leading: Icon(n['available'] ? Icons.check_circle : Icons.cancel, 
                    color: n['available'] ? Colors.green : Colors.red, size: 20),
                  title: Text('${n['host']}:${n['port']}', style: const TextStyle(fontSize: 13)),
                  subtitle: Text('${n['protocol']} — ${n['latency_ms']}ms', style: const TextStyle(fontSize: 11)),
                ),
              )),
            ],

            const SizedBox(height: 32),
          ],
        ),
      ),
    );
  }
}
