# Network Checker

Monitor seus servidores domésticos com ping e verificação de portas, rodando em modo daemon com notificações automáticas.

## Recursos

- 🖥️ **Configuração por servidor**: Nome, IP e portas específicas para cada servidor
- 🔄 **Modo daemon**: Monitoramento contínuo em background
- 🔔 **Notificações**: Desktop (Linux), webhook (Home Assistant) e arquivo de log
- 📍 **Configuração automática**: Busca em locais padrão, sem precisar especificar arquivo
- ⚡ **Rápido e paralelo**: Usa Rayon para verificações simultâneas

## Instalação

```bash
cargo build --release
```

## Configuração

Crie o arquivo de configuração em um dos locais:
- `./network_checker.toml` (diretório atual)
- `~/.config/network_checker/config.toml`
- `/etc/network_checker/config.toml`

Exemplo básico:

```toml
[[servers]]
name = "Proxmox"
host = "192.168.1.10"
ports = [22, 8006]

[[servers]]
name = "NAS"
host = "192.168.1.11"
ports = [22, 445, 2049]

[settings]
check_interval_secs = 60

[settings.notifications]
desktop = true

[settings.notifications.webhook]
url = "http://192.168.1.100:8123/api/webhook/network_checker"

[settings.notifications.log]
path = "~/network_checker.log"
```

Veja `config.example.toml` para mais opções.

## Uso

```bash
# Verificação única
./network_checker

# Modo daemon (monitoramento contínuo)
./network_checker --daemon

# Usar arquivo específico
./network_checker --file meu-config.toml
```

## Notificações

### Desktop (Linux)
Requer `libnotify` instalado. Mostra popup quando servidor muda de status.

### Webhook (Home Assistant)
Envia JSON POST com status do servidor:
```json
{
  "name": "Proxmox",
  "host": "192.168.1.10",
  "is_online": true,
  "open_ports": [22, 8006],
  "timestamp": "2025-09-30T12:34:56-03:00"
}
```

### Log
Registra mudanças de estado em arquivo de texto.

## Licença

MIT
