# Research: remote-form

**Pergunta decisória**: o schema de `config/providers` basta para renderizar um formulário por provedor sem inventar dados, e o que ele NÃO garante?

**Eixo** (`sources/provider-options.md`):

- O daemon anuncia por provedor todas as opções com tipo, obrigatoriedade, segredo, default, ajuda e exemplos `[EV]`.
- `FieldName` vazio: a chave do parâmetro é `Name` `[EV]`.
- Tipos observados incluem bool, int, string, listas e enums por `Examples` `[EV]` - os mesmos tipos do 014, com nomes diferentes.
- O que NÃO garante: validação de valor além do tipo (o daemon valida ao criar); opções condicionais (`provider` muda o conjunto exibido pelo rclone CLI? o schema é estático por provedor); segredos aparecem como `Sensitive: true` (mascarar é dever do cliente).

**Síntese**: o schema é suficiente para um formulário tipado e honesto por provedor; o que não for tipável degrada para texto com aviso, nunca para campo inventado.
