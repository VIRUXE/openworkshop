// European Portuguese. Literal expansion supports static labels and format strings.
#[rustfmt::skip]
macro_rules! portuguese {
    ("System default") => { "Idioma do sistema" };
    ("Language") => { "Idioma" };
    ("Restart OpenWorkshop to apply the language change.") => { "Reinicie o OpenWorkshop para aplicar a alteração de idioma." };
    ("     Fuel: {}") => { "     Combustível: {}" };
    ("     Power: {}") => { "     Potência: {}" };
    ("     Tuned: {}") => { "     Afinação: {}" };
    ("   [Std time: {} h]") => { "   [Tempo padrão: {} h]" };
    ("  (Additional Service)") => { "  (Serviço adicional)" };
    ("  - *Note:* {n}\n") => { "  - *Nota:* {n}\n" };
    ("# OpenWorkshop Technical Sheet\n\n- **Vehicle:** {}\n- **Engine Code:** {}\n- **Power:** {}\n- **MID:** `{}`\n\n") => { "# Ficha técnica OpenWorkshop\n\n- **Veículo:** {}\n- **Código do motor:** {}\n- **Potência:** {}\n- **MID:** `{}`\n\n" };
    ("## Service Schedule `{}`\n\n") => { "## Plano de manutenção `{}`\n\n" };
    ("## Technical Data (Sheet #{})\n\n| Item | Unit | Value |\n|---|---|---|\n") => { "## Dados técnicos (ficha n.º {})\n\n| Item | Unidade | Valor |\n|---|---|---|\n" };
    ("20x Recent") => { "20 recentes" };
    ("20x Recent Vehicles quick switcher") => { "Mudar para um dos 20 veículos recentes" };
    ("ABS/Brakes") => { "ABS/Travões" };
    ("AC Pressure (DIAPRESS)") => { "Pressão do A/C (DIAPRESS)" };
    ("AC service connectors") => { "Ligações de serviço do A/C" };
    ("Abbreviations ({})") => { "Abreviaturas ({})" };
    ("Adjust the hourly rate inline or set your default currency and rate in F3 Set-up.") => { "Ajuste o preço por hora aqui ou defina a moeda e o preço nas definições (F3)." };
    ("Agricultural / Tractors") => { "Agrícolas / Tratores" };
    ("Agricultural machinery and tractors") => { "Máquinas agrícolas e tratores" };
    ("Air brakes") => { "Travões pneumáticos" };
    ("Air conditioning") => { "Ar condicionado" };
    ("Alignment Notes (WANOTES)") => { "Notas de alinhamento (WANOTES)" };
    ("All") => { "Todos" };
    ("All ({})") => { "Todos ({})" };
    ("All Vehicles") => { "Todos os veículos" };
    ("All Years") => { "Todos os anos" };
    ("Amber notes show official SGNOTES footnotes; '+charge' indicates additional chargeable work.") => { "As notas a amarelo são do SGNOTES. «+custo» indica trabalho cobrado à parte." };
    ("Anti-lock brake systems") => { "Sistemas antibloqueio de travagem" };
    ("Appearance") => { "Aspeto" };
    ("Apply") => { "Aplicar" };
    ("Archive Key (optional):") => { "Chave do arquivo (opcional):" };
    ("Archive Release: {prod} (VersionNo {ver})") => { "Edição: {prod} (versão {ver})" };
    ("Archive loader thread stopped unexpectedly.") => { "O carregamento do arquivo parou inesperadamente." };
    ("AutoData Directory") => { "Pasta do AutoData" };
    ("AutoData Directory: {}") => { "Pasta do AutoData: {}" };
    ("Back") => { "Voltar" };
    ("Back (Esc)") => { "Voltar (Esc)" };
    ("Battery disconnection and reconnection") => { "Desligar e voltar a ligar a bateria" };
    ("Borderless Fullscreen (F11 toggles anytime; starts maximized otherwise)") => { "Ecrã inteiro sem margens (F11 para alternar, caso contrário inicia maximizado)" };
    ("Brake disc and drum dimensions") => { "Dimensões dos discos e tambores de travão" };
    ("Browse Folder...") => { "Procurar pasta…" };
    ("COMMON/MIDS.IDF not found at entered path") => { "COMMON/MIDS.IDF não encontrado na pasta indicada" };
    ("Cabin filter") => { "Filtro do habitáculo" };
    ("Callout Legend (Document-Scoped)") => { "Legenda das referências do documento" };
    ("Callout {} (type {})") => { "Referência {} (tipo {})" };
    ("Capacity") => { "Capacidade" };
    ("Catalog Info") => { "Catálogo" };
    ("Catalog coverage statistics & directory info") => { "Estatísticas do catálogo e informações da pasta" };
    ("Change (F8)...") => { "Alterar (F8)…" };
    ("Check one or more labour operations to calculate total standard hours and estimated workshop cost.") => { "Selecione operações para calcular o tempo padrão total e o custo previsto." };
    ("Checking range - Front wheels") => { "Valores de controlo das rodas dianteiras" };
    ("Checking range - Front wheels / Setting data - All wheels (shared header)") => { "Controlo das rodas dianteiras e regulação" };
    ("Choose Data Category") => { "Escolher categoria" };
    ("Choose data category") => { "Escolher categoria" };
    ("Classic Light") => { "Claro clássico" };
    ("Clear") => { "Limpar" };
    ("Clear selection") => { "Limpar seleção" };
    ("Click 'Complete data list' to expand/collapse every section, or click individual yellow-arrow bars.") => { "Clique em «Lista completa» para abrir ou fechar todas as secções ou use as setas amarelas para cada secção." };
    ("Click any card to open the full Zoom Graphic viewer with mouse-wheel zoom, click-drag pan, hotspot callouts, and PNG export.") => { "Clique numa imagem para ampliar com a roda do rato, arrastar, ver referências ou exportar em PNG." };
    ("Click any code to inspect cross-referenced vehicle diagnostic documents and jump straight to a matching vehicle.") => { "Clique num código para consultar documentos de diagnóstico e abrir um veículo associado." };
    ("Click any colored module button or icon tile to open that dataset for the active vehicle.") => { "Clique num botão colorido ou num ícone para consultar os dados do veículo." };
    ("Click any service interval row to expand its 7-phase workshop checklist joined live from SGOPS.IDF.") => { "Clique num intervalo para ver as sete fases da revisão (SGOPS.IDF)." };
    ("Click blue Diagram chips to inspect schematics and interactive callouts.") => { "Clique nos botões azuis de esquema para consultar referências interativas." };
    ("Click blue Diagram chips to open the interactive zoom/pan illustration viewer.") => { "Clique nos botões azuis de esquema para ampliar e deslocar a imagem." };
    ("Click highlighted OBD fault code pills (e.g. P0420) to inspect full DTC details in a popup.") => { "Clique num código OBD realçado (p. ex. P0420) para ver os detalhes." };
    ("Click to open Zoom Graphic & Callouts") => { "Ampliar imagem e ver referências" };
    ("Click yellow warning triangles (!) to expand official inline TDNOTES footnotes.") => { "Clique nos triângulos amarelos para consultar as notas TDNOTES." };
    ("Close") => { "Fechar" };
    ("Complete data list") => { "Lista completa" };
    ("Component locations") => { "Localização dos componentes" };
    ("Component testing") => { "Teste de componentes" };
    ("Config file: {}") => { "Ficheiro de configuração: {}" };
    ("Confirm vehicle selection / close popup or navigate back") => { "Confirmar veículo, fechar janela ou voltar" };
    ("Could not open selected AutoData Directory") => { "Não foi possível abrir a pasta do AutoData" };
    ("Cross-Platform Native Rust Workshop Reference") => { "Manual de oficina multiplataforma em Rust" };
    ("Ctrl+F10 opens Wiring Diagram Help (DIN 72552 terminal codes), searchable Abbreviations, and the Wire Colour Key.") => { "Ctrl+F10 abre a ajuda dos esquemas elétricos (DIN 72552), as abreviaturas e a legenda das cores dos fios." };
    ("Ctrl+F11 opens Dashboard Warning Symbols (WLS), AC Pressure Diagnosis (DIAPRESS), and Wheel Alignment Notes (WANOTES).") => { "Ctrl+F11 abre os avisos do painel (WLS), o diagnóstico da pressão do A/C (DIAPRESS) e as notas de alinhamento (WANOTES)." };
    ("Currency:") => { "Moeda:" };
    ("Current Screen: {context_title}") => { "Ecrã atual: {context_title}" };
    ("DTC Details - {}") => { "Detalhes do DTC - {}" };
    ("DTC Lookup") => { "Pesquisar DTC" };
    ("Diagnostic Document Cross-References ({} document(s))") => { "Referências de diagnóstico ({} documentos)" };
    ("Diagnostic Trouble Codes (DTC)") => { "Códigos de avaria (DTC)" };
    ("Diagnostic trouble codes") => { "Códigos de avaria" };
    ("Diagram {img_id}") => { "Esquema {img_id}" };
    ("Diesel") => { "Gasóleo" };
    ("Dimensions") => { "Dimensões" };
    ("Direct Diagrams ({}):") => { "Esquemas diretos ({}):" };
    ("Double-click any variant or press Enter / OK to open Choose Data Category.") => { "Faça duplo clique numa variante ou prima Enter ou OK para escolher a categoria." };
    ("Drain and refill locations") => { "Pontos de drenagem e enchimento" };
    ("Electric") => { "Elétrico" };
    ("Electric parking brake") => { "Travão de estacionamento elétrico" };
    ("Electrical & Wiring Reference (DIN 72552, Abbreviations, Wire Colours)") => { "Referências elétricas (DIN 72552, abreviaturas e cores dos fios)" };
    ("Electrical & Wiring Reference: DIN 72552, Abbreviations, Wire Colours") => { "Referências elétricas, DIN 72552, abreviaturas e cores dos fios" };
    ("Electrical & Workshop Reference Banks (Ctrl+F10 / Ctrl+F11)") => { "Referências elétricas e de oficina (Ctrl+F10 / Ctrl+F11)" };
    ("Enable one or more categories above to display illustrations.") => { "Selecione pelo menos uma categoria para ver as ilustrações." };
    ("Engine") => { "Motor" };
    ("Engine code") => { "Código do motor" };
    ("Engine code : {}") => { "Código do motor: {}" };
    ("Engine management") => { "Gestão do motor" };
    ("Engine management - Component testing") => { "Gestão do motor - Teste de componentes" };
    ("Engine management - Pin data") => { "Gestão do motor - Terminais" };
    ("Engine management - Trouble shooter") => { "Gestão do motor - Diagnóstico de avarias" };
    ("Enter an engine code, make/model, displacement, or MID to jump directly to a vehicle.") => { "Introduza o código do motor, a marca/modelo, a cilindrada ou o MID para abrir um veículo." };
    ("Est. Total: {currency}{}") => { "Total previsto: {} {currency}" };
    ("Export Sheet") => { "Exportar ficha" };
    ("Export failed: {e}") => { "Erro ao exportar: {e}" };
    ("Exported: {}") => { "Exportado: {}" };
    ("F1 - Help: {context_title}") => { "F1 - Ajuda: {context_title}" };
    ("F3 - Set-up & Preferences") => { "F3 - Definições e preferências" };
    ("F5 - Engine Code & Vehicle Quick Search") => { "F5 - Pesquisa rápida de motores e veículos" };
    ("F6 - Last 20 Vehicles (20x)") => { "F6 - Últimos 20 veículos" };
    ("F8 - Select Vehicle Type") => { "F8 - Escolher tipo de veículo" };
    ("F8 Vehicle Type Filter: {} ({} engines)") => { "F8 Tipo de veículo: {} ({} motores)" };
    ("F9 - OpenWorkshop Catalog Information") => { "F9 - Catálogo do OpenWorkshop" };
    ("Fastener") => { "Elemento de fixação" };
    ("Figures:") => { "Figuras:" };
    ("Filter callouts or wire codes...") => { "Filtrar referências ou códigos dos fios…" };
    ("Filter list...") => { "Filtrar lista…" };
    ("Filter task:") => { "Filtrar tarefa:" };
    ("Filter the Model Selection catalog by vehicle class:") => { "Filtrar o catálogo por tipo de veículo:" };
    ("Filter:") => { "Filtro:" };
    ("Find in document...") => { "Procurar no documento…" };
    ("Find:") => { "Procurar:" };
    ("Fit") => { "Ajustar" };
    ("Fluid") => { "Fluido" };
    ("Fluid Specs ({})") => { "Especificações dos fluidos ({})" };
    ("Folder containing COMMON/, ENG/, and GRAPHICS/ .IDF files (for example ADCDA2).") => { "Pasta com os ficheiros .IDF em COMMON/, ENG/ e GRAPHICS/ (p. ex. ADCDA2)." };
    ("Front (bar / psi)") => { "Dianteiros (bar / psi)" };
    ("Fuel system") => { "Sistema de alimentação" };
    ("Function Keys & Navigation") => { "Teclas de função e navegação" };
    ("General tightening torques") => { "Binários de aperto gerais" };
    ("Global DTC Code Browser (F2)") => { "Pesquisa de DTC (F2)" };
    ("Global Diagnostic Trouble Code (DTC) lookup across all codes") => { "Pesquisar em todos os códigos de avaria" };
    ("Global Diagnostic Trouble Codes (OBD-II / Manufacturer)") => { "Códigos de avaria (OBD-II / fabricante)" };
    ("Global Workshop Reference (Ctrl+F10 / Ctrl+F11)") => { "Referências de oficina (Ctrl+F10 / Ctrl+F11)" };
    ("Glow plugs") => { "Velas de incandescência" };
    ("Graphics Indexed (24 .IDF Containers)") => { "Imagens indexadas (24 arquivos .IDF)" };
    ("Guided Diagnostics") => { "Diagnóstico guiado" };
    ("Header / Vehicle identity") => { "Cabeçalho / Identificação do veículo" };
    ("Heavy goods vehicles (HGV), trucks, and coaches/buses") => { "Pesados de mercadorias e de passageiros" };
    ("Help & Safety Guide") => { "Ajuda e segurança" };
    ("High-Voltage EV, Hybrid & Gas Safety Warnings") => { "Avisos de segurança para veículos elétricos de alta tensão, híbridos e a gás" };
    ("Hourly Rate:") => { "Preço por hora:" };
    ("Hybrid") => { "Híbrido" };
    ("Hybrid / Electric / Gas / Flex") => { "Híbrido / Elétrico / Gás / Flex" };
    ("Hybrid, battery electric (EV), LPG/CNG bi-fuel, and E85 flex-fuel models") => { "Híbridos, elétricos, bicombustível GPL/GNC e flex E85" };
    ("ITEM #{iid}") => { "ITEM N.º {iid}" };
    ("Ignition system") => { "Sistema de ignição" };
    ("Illustration {img_id}") => { "Ilustração {img_id}" };
    ("Illustration {} was not found in the .IDF graphics containers.") => { "Ilustração {} não encontrada nos arquivos gráficos .IDF." };
    ("Image {} unavailable") => { "Imagem {} indisponível" };
    ("Included Jobs") => { "Operações incluídas" };
    ("Injection system") => { "Sistema de injeção" };
    ("Inspect DTC code details") => { "Ver detalhes do código de avaria" };
    ("Jacking points") => { "Pontos de elevação" };
    ("Key programming") => { "Programação de chaves" };
    ("Keyboard Shortcuts") => { "Atalhos de teclado" };
    ("Known Fixes & Bulletins (TSB.IDF)") => { "Soluções conhecidas e boletins (TSB.IDF)" };
    ("Known fixes and bulletins") => { "Soluções conhecidas e boletins" };
    ("LPG / Gas") => { "GPL / Gás" };
    ("Laden Front") => { "Dianteiros com carga" };
    ("Laden Rear") => { "Traseiros com carga" };
    ("Leave blank for 3.45 (CDA3.44), or enter key / 40-hex SHA-1") => { "Deixe em branco para 3.45 (CDA3.44) ou introduza a chave ou o SHA-1 de 40 dígitos hexadecimais." };
    ("Light Commercial / Vans") => { "Comerciais ligeiros / Furgões" };
    ("Light commercial delivery vans and panel vans") => { "Carrinhas comerciais e furgões ligeiros" };
    ("Loaded cleanly{ver_suffix}") => { "Carregado com sucesso{ver_suffix}" };
    ("Lubricants and capacities") => { "Lubrificantes e capacidades" };
    ("Lubricants and capacities > Engine oil options") => { "Lubrificantes e capacidades > Opções de óleo do motor" };
    ("Lubricants and capacities > Other lubricants and capacities") => { "Lubrificantes e capacidades > Outros lubrificantes e capacidades" };
    ("Lubricants and capacities > Preferred engine oil") => { "Lubrificantes e capacidades > Óleo do motor recomendado" };
    ("Main Text") => { "Texto principal" };
    ("Make/Model  : {}") => { "Marca/modelo: {}" };
    ("Manufacturer") => { "Marca" };
    ("Manufacturers / Models / Engines") => { "Marcas / Modelos / Motores" };
    ("Markdown Sheet") => { "Ficha Markdown" };
    ("Model Selection (F4)") => { "Seleção de modelo (F4)" };
    ("Model range") => { "Gama de modelos" };
    ("No abbreviations match your filter.") => { "Nenhuma abreviatura corresponde ao filtro." };
    ("No matching engine variants for this filter.") => { "Nenhuma variante de motor corresponde à seleção." };
    ("No matching technical items.") => { "Sem dados técnicos correspondentes." };
    ("No operation lines attached to this sequence.") => { "Sem operações associadas." };
    ("No repair time operations match your filter.") => { "Nenhuma operação corresponde ao filtro." };
    ("No repair times records linked to this vehicle.") => { "Sem tempos de reparação para este veículo." };
    ("No service illustrations linked to this vehicle.") => { "Sem ilustrações de manutenção para este veículo." };
    ("No service schedules linked to this vehicle.") => { "Sem planos de manutenção para este veículo." };
    ("No structured fluid specification candidates linked (check Technical Data sheet for full lubricants & capacities).") => { "Consulte os lubrificantes e as capacidades na ficha técnica." };
    ("No structured torque specification candidates linked (check Technical Data sheet for raw torque values).") => { "Consulte os binários de aperto na ficha técnica." };
    ("No technical sheet records linked to this vehicle.") => { "Sem ficha técnica para este veículo." };
    ("No timing belt / chain / gear procedures linked to this vehicle.") => { "Sem procedimentos de distribuição para este veículo." };
    ("No tyre pressure tables linked to this vehicle.") => { "Sem tabelas de pressão dos pneus para este veículo." };
    ("No vehicle-specific diagnostic document mentions found for this code.") => { "Nenhum documento de diagnóstico de veículos menciona este código." };
    ("No vehicles match that query.") => { "Nenhum veículo corresponde à pesquisa." };
    ("No vehicles opened yet. Select any vehicle from Model Selection to populate your 20x history.") => { "Selecione um veículo para iniciar o histórico dos últimos 20 veículos." };
    ("No {section_title} records linked to this vehicle.") => { "Sem registos de {section_title} para este veículo." };
    ("No {} data for this vehicle") => { "Sem dados de {} para este veículo" };
    ("Normal (1.0)") => { "Normal (1,0)" };
    ("Note {}#{} - {}") => { "Nota {}#{} - {}" };
    ("Note: {note}") => { "Nota: {note}" };
    ("Official Workshop Safety Notices (EV / Hybrid / Gas)") => { "Avisos oficiais de segurança (elétricos / híbridos / gás)" };
    ("Offline-first workshop technical reference reading directly from .IDF archive containers on demand.") => { "Manual de oficina para consulta local com leitura direta de arquivos .IDF." };
    ("Open F3 Set-up & Choose AutoData Directory...") => { "Abrir definições (F3) e escolher pasta do AutoData…" };
    ("Open Vehicle") => { "Abrir veículo" };
    ("Open this context-sensitive Help & Safety guide") => { "Abrir ajuda contextual e guia de segurança" };
    ("Open zoomable diagram & callouts") => { "Ampliar esquema e ver referências" };
    ("Open {mid} ({} vehicles)") => { "Abrir {mid} ({} veículos)" };
    ("Open {} ({count} linked items)") => { "Abrir {} ({count} itens associados)" };
    ("OpenWorkshop (Native Cross-Platform Rust)") => { "OpenWorkshop (aplicação multiplataforma em Rust)" };
    ("OpenWorkshop - Model selection") => { "OpenWorkshop - Seleção de modelo" };
    ("OpenWorkshop - Offline Technical Reference") => { "OpenWorkshop - Manual técnico offline" };
    ("Other") => { "Outros" };
    ("PNG image") => { "Imagem PNG" };
    ("Passenger Cars") => { "Ligeiros de passageiros" };
    ("Petrol") => { "Gasolina" };
    ("Petrol, diesel, hybrid, electric, LPG, and flex-fuel passenger cars") => { "Ligeiros a gasolina, gasóleo, GPL, híbridos, elétricos e flex" };
    ("Phase {phase_num}") => { "Fase {phase_num}" };
    ("Pick Year, Manufacturer, Model range, and Engine across the 4 columns, then select an Engine code variant at the bottom.") => { "Escolha o ano, a marca, o modelo e o motor nas quatro colunas. Selecione a variante do motor em baixo." };
    ("Pin data") => { "Dados dos terminais" };
    ("Prerequisites") => { "Pré-requisitos" };
    ("Press Esc or F4 to return to Model Selection.") => { "Prima Esc ou F4 para voltar à seleção de modelo." };
    ("Press F5 (or Ctrl+K) to jump directly to any vehicle by engine code, model, or MID.") => { "Prima F5 ou Ctrl+K para procurar por código do motor, modelo ou MID." };
    ("Press F8 to filter by Vehicle Type (Cars, Vans, Trucks/HGV, Tractors, or EV/Hybrid/Gas).") => { "Prima F8 para filtrar por tipo de veículo." };
    ("Probable cause: {}") => { "Causa provável: {}" };
    ("Procedure Steps ({})") => { "Etapas do procedimento ({})" };
    ("Qty: {qty}") => { "Qtd.: {qty}" };
    ("Quick Search by engine code, make, model, or MID") => { "Pesquisa rápida por código do motor, marca, modelo ou MID" };
    ("REPLACE BOLTS") => { "SUBSTITUIR PARAFUSOS" };
    ("Rate:") => { "Preço/h:" };
    ("Reading .IDF archives from {}...") => { "A ler arquivos .IDF de {}…" };
    ("Rear (bar / psi)") => { "Traseiros (bar / psi)" };
    ("Recessed/grayed buttons indicate categories not present in the archive for this engine.") => { "Os botões a cinzento indicam categorias indisponíveis para este motor." };
    ("Reference Bank") => { "Referências" };
    ("Reference: {} (ADB #{})") => { "Referência: {} (ADB n.º {})" };
    ("Repair Times") => { "Tempos de reparação" };
    ("Repair Times & Workshop Estimator") => { "Tempos de reparação e orçamento" };
    ("Repair times") => { "Tempos de reparação" };
    ("Replacement Interval:") => { "Intervalo de substituição:" };
    ("Replacement Parts Referenced") => { "Peças de substituição indicadas" };
    ("Reset Estimate") => { "Limpar orçamento" };
    ("Reset to Auto-Detect") => { "Repor deteção automática" };
    ("Return to 4-column Model Selection") => { "Voltar à seleção de modelo em quatro colunas" };
    ("Rim") => { "Jante" };
    ("Save PNG...") => { "Guardar PNG…" };
    ("Save failed: {e}") => { "Erro ao guardar: {e}" };
    ("Saved to {}") => { "Guardado em {}" };
    ("Search") => { "Pesquisar" };
    ("Search abbreviation or meaning:") => { "Pesquisar abreviatura ou significado:" };
    ("Search all OBD-II and manufacturer DTC codes by code prefix or fault description.") => { "Pesquisar códigos OBD-II e do fabricante" };
    ("Search job:") => { "Pesquisar operação:" };
    ("Search label, value or note...") => { "Pesquisar designação, valor ou nota…" };
    ("Search:") => { "Pesquisar:" };
    ("Select AutoData Directory (containing COMMON/, ENG/, GRAPHICS/ .IDF files)") => { "Escolher pasta do AutoData com ficheiros .IDF (COMMON/, ENG/, GRAPHICS/)" };
    ("Select a DTC code to inspect details and vehicle document mentions.") => { "Selecione um código para ver os detalhes e os documentos associados." };
    ("Select a document from the list.") => { "Selecione um documento da lista." };
    ("Serpentine belt routing") => { "Percurso da correia de acessórios" };
    ("Service Illustrations & Zoom Viewer") => { "Ilustrações de manutenção com ampliação" };
    ("Service Indicator Reset") => { "Reinicialização do indicador de revisão" };
    ("Service Indicator Reset ({})") => { "Reinicialização do indicador de revisão ({})" };
    ("Service Schedules & Indicator Reset") => { "Planos de manutenção e reinicialização do indicador" };
    ("Service Schedules (SGOPS / SGNOTES)") => { "Planos de manutenção (SGOPS / SGNOTES)" };
    ("Service Schedules ({})") => { "Planos de manutenção ({})" };
    ("Service Seq {}") => { "Revisão {}" };
    ("Service Summary Sheets") => { "Fichas de resumo da manutenção" };
    ("Service checks and adjustments") => { "Verificações e ajustes de manutenção" };
    ("Service illustrations") => { "Ilustrações de manutenção" };
    ("Service indicator") => { "Indicador de revisão" };
    ("Service schedules") => { "Planos de manutenção" };
    ("Set-up") => { "Definições" };
    ("Set-up: AutoData Directory, Classic/Dark theme, UI scale, labour rate") => { "Definições da pasta do AutoData, tema, escala e preço da mão de obra" };
    ("Setting data - All wheels") => { "Valores de regulação de todas as rodas" };
    ("Sheet #{}") => { "Ficha n.º {}" };
    ("Show All Vehicles") => { "Mostrar todos os veículos" };
    ("Show callout boxes") => { "Mostrar referências" };
    ("Show every car, van, truck, bus, and tractor in the catalog") => { "Mostrar ligeiros, furgões, camiões, autocarros e tratores" };
    ("Showing {} of {} matching codes") => { "A mostrar {} de {} códigos encontrados" };
    ("Spark plugs") => { "Velas de ignição" };
    ("Special Tools") => { "Ferramentas especiais" };
    ("Standard") => { "Padrão" };
    ("Starting OpenWorkshop...") => { "A iniciar o OpenWorkshop…" };
    ("Starting and charging") => { "Arranque e carga" };
    ("Summary Sheets ({})") => { "Fichas de resumo ({})" };
    ("Switch to the Service Indicator Reset tab for dashboard reset procedures.") => { "Consulte o separador de reinicialização do indicador de revisão para ver o procedimento no painel." };
    ("TIMING MARK") => { "MARCA DE DISTRIBUIÇÃO" };
    ("TPMS Procedures ({})") => { "Procedimentos TPMS ({})" };
    ("Technical Data & Wheel Alignment") => { "Dados técnicos e alinhamento da direção" };
    ("Technical Data ({})") => { "Dados técnicos ({})" };
    ("Technical Data / Alignment / RT Sheets") => { "Dados técnicos / Alinhamento / Tempos de reparação" };
    ("Technical Document Reader") => { "Leitor de documentos técnicos" };
    ("Technical Note Banks (TDNOTES.IDF)") => { "Notas técnicas (TDNOTES.IDF)" };
    ("Technical data") => { "Dados técnicos" };
    ("Technical note") => { "Nota técnica" };
    ("The Timing tile automatically switches between Timing belts, Timing chains, and Timing gears.") => { "A opção de distribuição adapta-se automaticamente ao tipo de transmissão por correia, corrente ou engrenagens." };
    ("The top quick-access icon bar previews available data modules live for the highlighted engine.") => { "Os ícones superiores indicam os módulos disponíveis para o motor selecionado." };
    ("Theme:") => { "Tema:" };
    ("Tightening torques") => { "Binários de aperto" };
    ("Tightening torques > Chassis tightening torques") => { "Binários de aperto > Chassis" };
    ("Tightening torques > Cylinder head") => { "Binários de aperto > Cabeça do motor" };
    ("Tightening torques > Other engine tightening torques") => { "Binários de aperto > Outros binários do motor" };
    ("Timing Procedure") => { "Procedimento de distribuição" };
    ("Timing Procedures (TB.IDF)") => { "Procedimentos de distribuição (TB.IDF)" };
    ("Timing belts") => { "Correias de distribuição" };
    ("Timing chains") => { "Correntes de distribuição" };
    ("Timing gears") => { "Engrenagens de distribuição" };
    ("Toggle borderless fullscreen mode") => { "Alternar ecrã inteiro sem margens" };
    ("Toggle the top checkboxes to filter Drain & refill locations, Serpentine belt routing, Jacking points, Cabin filter, and AC connectors.") => { "Use as caixas no topo para filtrar pontos de drenagem e enchimento, correia de acessórios, pontos de elevação, filtro do habitáculo e ligações do A/C." };
    ("Torque Specs ({})") => { "Binários de aperto ({})" };
    ("Total Labour: {total_hours} hrs") => { "Mão de obra total: {total_hours} h" };
    ("Trouble shooter") => { "Diagnóstico de avarias" };
    ("Trucks / HGV & Buses") => { "Camiões e autocarros" };
    ("Tuned for") => { "Afinação para" };
    ("Tuning and emissions") => { "Afinação e emissões" };
    ("Type engine code (e.g. Z19DTH, 199B1.000), model (Golf 1.9 TDI), or MID (ALF00051)...") => { "Introduza o código do motor (Z19DTH), modelo (Golf 1.9 TDI) ou MID (ALF00051)…" };
    ("Tyre Pressure Monitoring System (TPMS)") => { "Sistema de controlo da pressão dos pneus (TPMS)" };
    ("Tyre Pressures ({})") => { "Pressão dos pneus ({})" };
    ("Tyre pressure monitoring system") => { "Sistema de controlo da pressão dos pneus" };
    ("Tyre pressures") => { "Pressão dos pneus" };
    ("Tyre size") => { "Medida dos pneus" };
    ("UI Scale:") => { "Escala da interface:" };
    ("Unmapped item") => { "Item sem correspondência" };
    ("Use the Filter box to search labels, values, and note contents live, or click Export Sheet to save Markdown.") => { "Use o filtro para pesquisar designações, valores e notas ou exporte a ficha em Markdown." };
    ("Use the left filter bar and system badges to narrow bulletins or system documents.") => { "Use o filtro à esquerda e os botões dos sistemas para limitar os boletins ou documentos." };
    ("VIN / Cyl. head / OBD / Battery") => { "VIN / Cabeça do motor / OBD / Bateria" };
    ("Variant") => { "Variante" };
    ("Vehicle Link Maps (MIDLINKS.IDF)") => { "Relações entre veículos (MIDLINKS.IDF)" };
    ("Vehicle Type Filter (Cars / Vans / Trucks / Tractors)") => { "Tipo de veículo (ligeiros / comerciais / pesados / tratores)" };
    ("Vehicle Type filter (Cars / Vans / Trucks / Tractors / EV-Hybrid)") => { "Tipo de veículo (ligeiros / comerciais / pesados / tratores / elétricos e híbridos)" };
    ("Vehicle identification") => { "Identificação do veículo" };
    ("Vehicles") => { "Veículos" };
    ("Warning Symbols & Reference Banks") => { "Símbolos de aviso e referências" };
    ("Warning Symbols (Ctrl+F11)") => { "Símbolos de aviso (Ctrl+F11)" };
    ("Warning Symbols (WLS), AC Pressure Diagnosis, Alignment Notes") => { "Símbolos de aviso (WLS), pressão do A/C e notas de alinhamento" };
    ("Warning symbols & references") => { "Símbolos de aviso e referências" };
    ("Wheel Alignment Data ({} sheet(s))") => { "Alinhamento da direção ({} fichas)" };
    ("Wheel alignment") => { "Alinhamento da direção" };
    ("Wire Colours & Safety") => { "Cores dos fios e segurança" };
    ("Wire colour: {col_name}") => { "Cor do fio: {col_name}" };
    ("Wire colours") => { "Cores dos fios" };
    ("Wiring Colour Codes") => { "Códigos de cores dos fios" };
    ("Wiring Diagram Colour Key (WDCOLKEY)") => { "Legenda de cores dos esquemas elétricos (WDCOLKEY)" };
    ("Wiring Help & DIN 72552 (Ctrl+F10)") => { "Ajuda de esquemas elétricos e DIN 72552 (Ctrl+F10)" };
    ("Wiring diagrams") => { "Esquemas elétricos" };
    ("Workshop Dark") => { "Oficina escura" };
    ("Workshop Estimate: {selected_count} job(s)") => { "Orçamento de oficina (operações: {selected_count})" };
    ("Workshop Labour Rate (Repair Times Estimator)") => { "Preço da mão de obra para o orçamento de reparação" };
    ("Year") => { "Ano" };
    ("Your previous working archive ({}) is still active.") => { "O arquivo anterior ({}) continua ativo." };
    ("Zoom graphic - {}") => { "Ampliar imagem - {}" };
    ("e.g. P0420, misfire, oxygen sensor...") => { "P. ex. P0420, falha de ignição, sonda lambda…" };
    ("e.g. clutch, timing belt, alternator...") => { "P. ex. embraiagem, correia de distribuição, alternador…" };
    ("e.g. engine oil, brake fluid...") => { "P. ex. óleo do motor, líquido dos travões…" };
    ("{cnt} engines") => { "{cnt} motores" };
    ("{cnt} items") => { "{cnt} itens" };
    ("{m} months") => { "{m} meses" };
    ("{} - Figure {gid}") => { "{} - Figura {gid}" };
    ("{} - not available") => { "{} - indisponível" };
    ("{} chunks") => { "{} blocos" };
    ("{} diagrams") => { "{} esquemas" };
    ("{} hrs") => { "{} h" };
    ("{} interactive hotspot region(s) detected on diagram.") => { "Zonas interativas no esquema: {}" };
    ("{} miles") => { "{} milhas" };
    ("{} months") => { "{} meses" };
    ("{} note(s): {} - click to toggle") => { "Notas ({}): {} - clique para mostrar ou ocultar" };
    ("{} vehicles") => { "{} veículos" };
    ("• Ctrl+F10    - Electrical & Wiring Reference (DIN 72552, Abbreviations, Wire Colours)") => { "• Ctrl+F10    - Referências elétricas (DIN 72552, abreviaturas, cores dos fios)" };
    ("• Ctrl+F11    - Warning Symbols & Global Reference Banks (WLS/WANOTES/DIAPRESS)") => { "• Ctrl+F11    - Símbolos de aviso e referências (WLS/WANOTES/DIAPRESS)" };
    ("• Enter / Esc - Confirm vehicle / close popup or navigate back") => { "• Enter / Esc - Confirmar veículo, fechar janela ou voltar" };
    ("• F1          - Context-Sensitive Help & Safety Warnings") => { "• F1          - Ajuda contextual e avisos de segurança" };
    ("• F11         - Toggle Borderless Fullscreen") => { "• F11         - Alternar ecrã inteiro sem margens" };
    ("• F2          - Global DTC Code Browser") => { "• F2          - Pesquisa de códigos de avaria" };
    ("• F3          - Set-up (AutoData Directory, Theme, Scale, Labour Rate)") => { "• F3          - Definições (pasta, tema, escala e mão de obra)" };
    ("• F4          - Return to Model Selection") => { "• F4          - Voltar à seleção de modelo" };
    ("• F5 / Ctrl+K - Quick Search (Engine Code / Model / MID)") => { "• F5 / Ctrl+K - Pesquisa rápida (motor / modelo / MID)" };
    ("• F6          - Last 20x Recently Viewed Vehicles") => { "• F6          - Últimos 20 veículos consultados" };
    ("• F8          - Vehicle Type Filter (Cars / Vans / Trucks / Tractors / EV-Hybrid)") => { "• F8          - Filtrar por tipo de veículo" };
    ("• F9          - Catalog Information") => { "• F9          - Informações do catálogo" };
    ("▶ Show full TB source document ({tb_key})") => { "▶ Mostrar documento TB completo ({tb_key})" };
    ("▼ Hide full TB source document ({tb_key})") => { "▼ Ocultar documento TB completo ({tb_key})" };
    ("◀ Categories") => { "◀ Categorias" };
    ("⚠ Warnings & Precautions") => { "⚠ Avisos e precauções" };
    ("## Wheel Alignment (Sheet #{})\n\n| Item | Unit | Value |\n|---|---|---|\n") => { "## Alinhamento da direção (ficha n.º {})\n\n| Item | Unidade | Valor |\n|---|---|---|\n" };
    ("### Seq {} - {} km / {} mi / {} months (Std time: {} h)\n\n") => { "### Revisão {} - {} km / {} mi / {} meses (Tempo padrão: {} h)\n\n" };
    ("filter...") => { "filtrar…" };
    ("▲ +charge") => { "▲ +custo" };
    ("/hr") => { "/h" };
    ("Tightening torques > ") => { "Binários de aperto > " };
    ("Lubricants and capacities > ") => { "Lubrificantes e capacidades > " };
    ("Anti-lock braking system") => { "Sistema antibloqueio de travagem" };
    ("Electrical component locations") => { "Localização dos componentes elétricos" };
    ("Key operation and programming") => { "Funcionamento e programação de chaves" };
    ("ECM pinouts and test values") => { "Terminais e valores de teste da ECM" };
    ("SRS self-diagnosis") => { "Autodiagnóstico do SRS" };
    ("Service interval indicator") => { "Indicador de revisão" };
    ("Engine management layout") => { "Disposição dos componentes de gestão do motor" };
    ("Airbags and restraints") => { "Airbags e sistemas de retenção" };
    ("AC pressure diagnosis") => { "Diagnóstico da pressão do A/C" };
    ("Battery disconnection & reconnection") => { "Desligar e voltar a ligar a bateria" };
    ("Guided diagnostics") => { "Diagnóstico guiado" };
    ("Service summary sheets") => { "Fichas de resumo da manutenção" };
    ("Wheel alignment notes") => { "Notas de alinhamento da direção" };
    ("Wiring diagram help & DIN 72552") => { "Ajuda de esquemas elétricos e DIN 72552" };
    ("Dashboard warning symbols") => { "Símbolos de aviso do painel de instrumentos" };
    ("Workshop reference") => { "Referências de oficina" };
    ("Cabin / pollen filter") => { "Filtro do habitáculo / pólen" };
    ("Manual transmission") => { "Caixa manual" };
    ("Automatic transmission") => { "Caixa automática" };
    ("AT final drive / differential") => { "Transmissão final / diferencial da caixa automática" };
    ("Front axle / differential") => { "Eixo dianteiro / diferencial" };
    ("Rear axle / differential") => { "Eixo traseiro / diferencial" };
    ("Transfer box") => { "Caixa de transferência" };
    ("Automated manual transmission") => { "Caixa manual robotizada" };
    ("DPF additive tank") => { "Depósito de aditivo do filtro de partículas" };
    ("AdBlue / SCR tank") => { "Depósito de AdBlue / SCR" };
    ("Vehicle identification / VIN plate") => { "Identificação do veículo / chapa VIN" };
    ("Cylinder head tightening sequence") => { "Sequência de aperto da cabeça do motor" };
    ("Diagnostic link connector (OBD)") => { "Tomada de diagnóstico (OBD)" };
    ("Battery location") => { "Localização da bateria" };
    ("Cab tilt") => { "Basculamento da cabina" };
    ("Fuse boxes & relay plates") => { "Caixas de fusíveis e placas de relés" };
    ("Earth / ground points") => { "Pontos de massa" };
    ("Engine management wiring diagram") => { "Esquema elétrico da gestão do motor" };
    ("Engine management control module / fuses") => { "Módulo de gestão do motor / fusíveis" };
    ("ABS wiring diagram") => { "Esquema elétrico do ABS" };
    ("ABS component locations") => { "Localização dos componentes do ABS" };
    ("Airbag / SRS component locations") => { "Localização dos componentes do airbag / SRS" };
    ("Air conditioning wiring diagram") => { "Esquema elétrico do A/C" };
    ("Air conditioning fuses & relays") => { "Fusíveis e relés do A/C" };
    ("Air conditioning component locations") => { "Localização dos componentes do A/C" };
    ("ABS diagnostic connector") => { "Tomada de diagnóstico do ABS" };
    ("Immobilizer diagnostic connector") => { "Tomada de diagnóstico do imobilizador" };
    ("Transmission diagnostic connector") => { "Tomada de diagnóstico da transmissão" };
    ("WD: Air conditioning") => { "WD: Ar condicionado" };
    ("WD: Automatic transmission") => { "WD: Caixa automática" };
    ("WD: Body control module (BCM)") => { "WD: Módulo de controlo da carroçaria (BCM)" };
    ("WD: CAN / Data bus network") => { "WD: CAN / Rede de dados" };
    ("WD: Central locking") => { "WD: Fecho centralizado" };
    ("WD: Communications / Multiplex") => { "WD: Comunicações / Multiplexagem" };
    ("WD: Charging & starting") => { "WD: Carga e arranque" };
    ("WD: Diagnostic connector") => { "WD: Tomada de diagnóstico" };
    ("WD: Engine cooling fan") => { "WD: Ventoinha de arrefecimento do motor" };
    ("WD: Exterior lighting") => { "WD: Iluminação exterior" };
    ("WD: Electric windows") => { "WD: Vidros elétricos" };
    ("WD: Electric parking brake") => { "WD: Travão de estacionamento elétrico" };
    ("WD: Electric power steering") => { "WD: Direção assistida elétrica" };
    ("WD: Fuel injection / Engine") => { "WD: Injeção / Motor" };
    ("WD: Horn") => { "WD: Buzina" };
    ("WD: Heated screens / mirrors") => { "WD: Vidros e espelhos aquecidos" };
    ("WD: Audio / Infotainment") => { "WD: Áudio / Multimédia" };
    ("WD: Interior lighting") => { "WD: Iluminação interior" };
    ("WD: Electric mirrors") => { "WD: Espelhos elétricos" };
    ("WD: Manual / ASM transmission") => { "WD: Caixa manual / ASM" };
    ("WD: Navigation") => { "WD: Navegação" };
    ("WD: Power distribution / Fuses") => { "WD: Distribuição de energia / Fusíveis" };
    ("WD: Parking aid / Park distance") => { "WD: Ajuda ao estacionamento" };
    ("WD: Roof / Convertible top") => { "WD: Tejadilho / Capota" };
    ("WD: Cruise control") => { "WD: Regulador de velocidade" };
    ("WD: Sunroof") => { "WD: Teto de abrir" };
    ("WD: Heated seats") => { "WD: Bancos aquecidos" };
    ("WD: Vehicle / Van auxiliary") => { "WD: Equipamento auxiliar" };
    ("WD: Wipers & washers") => { "WD: Limpa-vidros e lava-vidros" };
    ("WD: Warning / Instrument cluster") => { "WD: Avisos / Painel de instrumentos" };
    ("Opening .IDF container directory tables...") => { "A abrir os índices dos arquivos .IDF…" };
    ("Loading SCRIPT labels, strings, and reference tables...") => { "A carregar textos e tabelas de referência…" };
    ("Decrypting & indexing vehicle tree from COMMON/MIDS.IDF...") => { "A decifrar e a indexar veículos em COMMON/MIDS.IDF…" };
    ("Indexing Diagnostic Trouble Codes from ENG/EOBD2.IDF & ENG/DTC.IDF...") => { "A indexar códigos de avaria de EOBD2.IDF e DTC.IDF…" };
    ("COMMON/MIDS.IDF not found under {}. Open F3 Set-up and set the AutoData Directory to your folder containing COMMON/, ENG/, and GRAPHICS/ .IDF files.") => { "COMMON/MIDS.IDF não encontrado em {}. Prima F3 e selecione a pasta do AutoData com os dados, COMMON/ e GRAPHICS/." };
    ("COMMON/MIDLINKS.IDF not found under {}") => { "COMMON/MIDLINKS.IDF não encontrado em {}" };
    ("Could not decrypt AutoData {prod} (version {ver}). Enter the archive key in F3 Set-up or choose a supported AutoData directory (3.45 / 3.41 PT-PT). ({err})") => { "Não foi possível decifrar o arquivo AutoData ({prod}, versão {ver}). Cada edição usa uma chave diferente. Em Definições (F3), indique a palavra-passe ou chave SHA-1 de 40 dígitos hexadecimais de {prod}, ou escolha uma pasta suportada (AutoData 3.45 / 3.41 PT-PT). ({err})" };
    ("Could not decrypt .IDF archives in {}. Choose a supported AutoData directory (3.45 / 3.41 PT-PT) or enter the archive key in F3 Set-up. ({err})") => { "Não foi possível decifrar os arquivos .IDF em {}. Escolha uma pasta suportada (AutoData 3.45 / 3.41 PT-PT) ou indique a chave nas definições (F3). ({err})" };
    ("See note {}") => { "Ver nota {}" };
    ("Description") => { "Descrição" };
    ("Part number") => { "Referência da peça" };
    ("Quantity") => { "Quantidade" };
}

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Language {
    #[default]
    #[serde(rename = "en")]
    English,
    #[serde(rename = "pt-PT")]
    Portuguese,
}

// Archive workers and the UI must use the same language for cached group names.
pub static LANGUAGE: OnceLock<Language> = OnceLock::new();

fn from_locale(locale: &str) -> Language {
    let tag = locale.split(['.', '@']).next().unwrap_or_default().replace('_', "-");
    if tag.eq_ignore_ascii_case("pt-PT") || tag.eq_ignore_ascii_case("pt") {
        Language::Portuguese
    } else {
        Language::English
    }
}

pub fn system_language() -> Language {
    static SYSTEM: OnceLock<Language> = OnceLock::new();
    *SYSTEM.get_or_init(|| from_locale(&sys_locale::get_locale().unwrap_or_default()))
}

#[test]
fn matches_supported_system_locales() {
    for locale in ["pt-PT", "pt_PT.UTF-8", "pt", "PT-pt"] {
        assert_eq!(from_locale(locale), Language::Portuguese);
    }
    for locale in ["en-GB", "pt-BR", "fr-FR", ""] {
        assert_eq!(from_locale(locale), Language::English);
    }
}

pub fn current() -> Language {
    LANGUAGE.get().copied().unwrap_or_default()
}

macro_rules! tr {
    ($key:tt) => {
        match $crate::pt_pt::current() {
            $crate::pt_pt::Language::English => $key,
            $crate::pt_pt::Language::Portuguese => portuguese!($key),
        }
    };
}

macro_rules! tr_format {
    ($key:tt $($args:tt)*) => {
        match $crate::pt_pt::current() {
            $crate::pt_pt::Language::English => format!($key $($args)*),
            $crate::pt_pt::Language::Portuguese => format!(portuguese!($key) $($args)*),
        }
    };
}

pub fn decimal(value: impl std::fmt::Display) -> String {
    let number = format!("{value:.2}");
    match current() {
        Language::English => number,
        Language::Portuguese => number.replace('.', ","),
    }
}
