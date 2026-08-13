import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:flutter_gen/gen_l10n/app_localizations.dart';
import 'package:shared_preferences/shared_preferences.dart';
import '../services/rust_bridge.dart';

class SettingsScreen extends StatefulWidget {
  const SettingsScreen({super.key});

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  String _dnsMode = 'doh';
  String _language = 'en';
  bool _pqCrypto = false;
  bool _circuitPadding = true;
  bool _killSwitch = false;
  String? _identity;
  String? _pqKeys;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final prefs = await SharedPreferences.getInstance();
    setState(() {
      _dnsMode = prefs.getString('dns_mode') ?? 'doh';
      _language = prefs.getString('language') ?? 'en';
      _pqCrypto = prefs.getBool('pq_crypto') ?? false;
      _circuitPadding = prefs.getBool('circuit_padding') ?? true;
      _killSwitch = prefs.getBool('kill_switch') ?? false;
    });
  }

  Future<void> _save() async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString('dns_mode', _dnsMode);
    await prefs.setString('language', _language);
    await prefs.setBool('pq_crypto', _pqCrypto);
    await prefs.setBool('circuit_padding', _circuitPadding);
    await prefs.setBool('kill_switch', _killSwitch);
    if (mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Saved')),
      );
    }
  }

  void _generateIdentity() {
    final id = RustBridge.generateIdentity();
    setState(() => _identity = id);
  }

  void _generatePQ() {
    final keys = RustBridge.pqGenerateKEM();
    setState(() => _pqKeys = keys);
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context)!;

    return Scaffold(
      appBar: AppBar(title: Text(l10n.settingsTitle)),
      body: ListView(
        children: [
          // DNS
          ListTile(
            leading: const Icon(Icons.dns),
            title: Text(l10n.dnsMode),
            trailing: DropdownButton<String>(
              value: _dnsMode,
              underline: const SizedBox(),
              items: [
                DropdownMenuItem(value: 'plain', child: Text(l10n.dnsPlain)),
                DropdownMenuItem(value: 'doh', child: Text(l10n.dnsDoh)),
                DropdownMenuItem(value: 'dot', child: Text(l10n.dnsDot)),
              ],
              onChanged: (v) => setState(() => _dnsMode = v!),
            ),
          ),

          // Language
          ListTile(
            leading: const Icon(Icons.language),
            title: Text(l10n.language),
            trailing: DropdownButton<String>(
              value: _language,
              underline: const SizedBox(),
              items: const [
                DropdownMenuItem(value: 'en', child: Text('English')),
                DropdownMenuItem(value: 'ru', child: Text('Русский')),
                DropdownMenuItem(value: 'zh', child: Text('中文')),
              ],
              onChanged: (v) => setState(() => _language = v!),
            ),
          ),

          const Divider(),

          // Advanced
          Padding(
            padding: const EdgeInsets.all(16),
            child: Text(l10n.advancedSettings, style: Theme.of(context).textTheme.titleMedium),
          ),

          SwitchListTile(
            secondary: const Icon(Icons.security),
            title: Text(l10n.pqCrypto),
            subtitle: const Text('Kyber768 + X25519 hybrid'),
            value: _pqCrypto,
            onChanged: (v) => setState(() => _pqCrypto = v),
          ),

          SwitchListTile(
            secondary: const Icon(Icons.shuffle),
            title: Text(l10n.circuitPadding),
            subtitle: const Text('Add noise to traffic patterns'),
            value: _circuitPadding,
            onChanged: (v) => setState(() => _circuitPadding = v),
          ),

          SwitchListTile(
            secondary: const Icon(Icons.block),
            title: Text(l10n.killSwitch),
            subtitle: const Text('Block all traffic if DPN fails'),
            value: _killSwitch,
            onChanged: (v) => setState(() => _killSwitch = v),
          ),

          const Divider(),

          // Identity
          Padding(
            padding: const EdgeInsets.all(16),
            child: Text(l10n.identity, style: Theme.of(context).textTheme.titleMedium),
          ),
          if (_identity != null)
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16),
              child: SelectableText(
                const JsonDecoder().convert(_identity!).toString(),
                style: const TextStyle(fontSize: 11, fontFamily: 'monospace'),
              ),
            ),
          Padding(
            padding: const EdgeInsets.all(16),
            child: ElevatedButton.icon(
              onPressed: _generateIdentity,
              icon: const Icon(Icons.fingerprint),
              label: Text(l10n.generate),
            ),
          ),

          const Divider(),

          // PQ Keys
          Padding(
            padding: const EdgeInsets.all(16),
            child: Text(l10n.pqKem, style: Theme.of(context).textTheme.titleMedium),
          ),
          if (_pqKeys != null)
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16),
              child: SelectableText(
                const JsonDecoder().convert(_pqKeys!).toString(),
                style: const TextStyle(fontSize: 11, fontFamily: 'monospace'),
              ),
            ),
          Padding(
            padding: const EdgeInsets.all(16),
            child: ElevatedButton.icon(
              onPressed: _generatePQ,
              icon: const Icon(Icons.key),
              label: Text(l10n.generate),
            ),
          ),

          const SizedBox(height: 16),
          Padding(
            padding: const EdgeInsets.all(16),
            child: FilledButton.icon(
              onPressed: _save,
              icon: const Icon(Icons.save),
              label: Text(l10n.save),
            ),
          ),

          ListTile(
            leading: const Icon(Icons.info_outline),
            title: Text(l10n.about),
            subtitle: Text(l10n.version),
          ),
        ],
      ),
    );
  }
}
