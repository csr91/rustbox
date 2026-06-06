# Visión — RustBox

## Qué es

RustBox es un motor de ejecución segura de código Rust generado por IA. El usuario le pide una tarea a cualquier IA (ChatGPT, Claude, Gemini, DeepSeek), recibe un snippet de Rust, lo pega en RustBox, y este lo compila y ejecuta de forma controlada.

El core de RustBox no sabe nada del dominio de la tarea. Su única responsabilidad es: recibir código, compilarlo dentro de un entorno seguro, ejecutarlo, y devolver el output.

## El problema que resuelve

Las IAs generan código útil pero el usuario no tiene dónde ejecutarlo de forma simple y segura. Copiar código a un proyecto propio requiere conocimiento técnico. RustBox es la capa que falta entre la IA y el resultado.

## Interfaz

App de escritorio nativa (Tauri). El usuario hace doble click en el ejecutable, se abre una ventana. Sin terminal, sin instalaciones previas, sin configuración.

A futuro: el mismo core Rust expuesto como API para una versión web con modelo de suscripción.

## Dos modos

### Lienzo

Hoja en blanco. El usuario trae su propio snippet generado por cualquier IA y lo ejecuta. RustBox actúa como motor puro.

Flujo:
1. Usuario le pide a la IA lo que necesita
2. Pega el snippet en RustBox
3. Ejecuta y ve el resultado

### Latas

Flujos predefinidos con IA integrada. Siempre hay IA en el flujo, pero RustBox guía al usuario y reduce la fricción.

**Lata corta** — el usuario elige una tarea, escribe una instrucción simple, RustBox construye el prompt, la IA devuelve el snippet, RustBox ejecuta.

Ejemplo: renombrar archivos en masa, crear estructura de carpetas, generar un archivo de texto.

**Lata larga** — el usuario elige una tarea que requiere contexto de un archivo. RustBox analiza el input (headers de un CSV, estructura de un JSON, lista de archivos) y arma un prompt inyectado con esa metadata. El usuario lo lleva a la IA, vuelve con el snippet, RustBox ejecuta.

Ejemplo: transformar un CSV, filtrar datos, cruzar dos archivos.

## Seguridad y encapsulamiento

El snippet que pega el usuario no corre libre. Se inyecta dentro de un boilerplate fijo que controla qué puede y qué no puede hacer. El usuario nunca ejecuta código arbitrario con acceso total al sistema.

## Visión a futuro

- **Flujos asíncronos y complejos** — usando Tokio, RustBox puede manejar tareas de larga duración, pipelines encadenados, operaciones paralelas.
- **Marketplace de latas** — usuarios avanzados publican latas, usuarios básicos las consumen. Modelo de comunidad.
- **SaaS** — el core Rust se expone como API, el frontend se vuelve web, se agrega auth y facturación. El código del core no cambia.
- **No limitado a transformaciones** — cualquier tarea automatizable: scraping, reportes, integraciones, notificaciones, procesamiento de imágenes.

## Stack

- **Rust** — core, compilación, ejecución segura
- **Tauri** — ventana de escritorio nativa, UI en HTML/CSS
- **Tokio** — runtime asíncrono (fases posteriores)
