# JuegoFinalSistemasDinamicos

## ¿Qué hace este programa?

Un juego desarrollado en Rust usando Bevy que organiza la lógica mediante entidades, componentes y sistemas (ECS). Los plugins encapsulan subsistemas como audio, jugador y puntuación.

## Diseño orientado a datos con Bevy

Bevy sigue un enfoque data-oriented: los componentes son estructuras de datos planos y los sistemas procesan esos datos en lotes. Esto mejora el rendimiento (cache-locality) y permite paralelización automática de sistemas.

## Estructura del proyecto

```
src/
├── main.rs              # Punto de entrada, registra plugins
├── components/          # Componentes (datos puros)
├── entities/            # Constructores de entidades
├── plugins/             # Plugins que agrupan sistemas y recursos
├── resources/           # Recursos globales (estado compartido)
├── states/              # Estados de la aplicación (menú, juego)
└── systems/             # Sistemas (lógica que procesa componentes)
```

## Ejecución

```bash
cargo run
```
