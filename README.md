# svod-plugin-protocol

Версионированный контракт gRPC для обмена между хостом и процессом интеграции.

Клиент и сервер генерируются через `tonic` при сборке. Исходная схема: [plugin.proto](proto/asoc/plugin/v1/plugin.proto). Пространство имён `asoc.plugin.v1` сохраняется для совместимости. В `Handshake` процесс подтверждает версию протокола, пакет и версию поставки до получения настроек. Ограничение на сообщение: 1 МиБ. Сервис `ObjectStore` добавляет операции Put, Get, Head и Delete для пакетов с `object_store: true`.

## Сборка

Rust stable, редакция 2024, `protoc`.

```sh
cargo test --locked
```

Подключение в продукте из соседнего каталога:

```toml
svod-plugin-protocol = { version = "0.1", path = "../svod-plugin-protocol" }
```
