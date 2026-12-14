const vscode = require('vscode');
const childProcess = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { LanguageClient } = require('vscode-languageclient/node');

const LANGUAGE = 'gold';
const BUILTINS = [
  ['print', '(value: i64 | f64 | bool | str) -> unit', 'Print a value followed by a newline.'],
  ['len', '(value: str | array) -> i64', 'Return the UTF-8 byte length of a string or the element count of an array.'],
  ['clone', '(value: str | array) -> same type', 'Make an owned copy of a string or array.'],
  ['assert', '(condition: bool) -> unit', 'Stop the program if the condition is false.'],
  ['to_f64', '(value: i64) -> f64', 'Convert an integer to a float.'],
  ['to_i64', '(value: f64) -> i64', 'Convert a float to an integer, truncating toward zero.'],
  ['to_str', '(value: i64 | f64) -> str', 'Format a number as text.'],
  ['new_i64', '(count: i64) -> [i64]', 'Create a zero-filled integer array.'],
  ['new_f64', '(count: i64) -> [f64]', 'Create a zero-filled float array.'],
  ['new_bool', '(count: i64) -> [bool]', 'Create a boolean array initialized to false.'],
  ['new_str', '(count: i64) -> [str]', 'Create a string array initialized with empty strings.'],
  ['substr', '(text: str, start: i64, count: i64) -> str', 'Copy a byte range from a string.'],
  ['chr', '(code: i64) -> str', 'Encode a Unicode code point as UTF-8.'],
  ['input', '() -> str', 'Read one line from standard input.'],
  ['read_file', '(path: str) -> str', 'Read a file. Returns an empty string when it cannot be read.'],
  ['write_file', '(path: str, content: str) -> bool', 'Replace a file with text.'],
  ['append_file', '(path: str, content: str) -> bool', 'Append text to a file.'],
  ['write_f64s', '(path: str, values: [f64]) -> bool', 'Write an array of floats in the binary checkpoint format.'],
  ['read_f64s', '(path: str) -> [f64]', 'Read floats from a binary checkpoint file.'],
  ['rand_f64', '() -> f64', 'Return the next deterministic random float.'],
  ['rand_i64', '(bound: i64) -> i64', 'Return a random integer from zero up to, but excluding, bound.'],
  ['rand_seed', '(seed: i64) -> unit', 'Set the deterministic random seed.'],
  ['sqrt', '(value: f64) -> f64', 'Return the square root.'],
  ['sin', '(value: f64) -> f64', 'Return the sine of an angle in radians.'],
  ['cos', '(value: f64) -> f64', 'Return the cosine of an angle in radians.'],
  ['tan', '(value: f64) -> f64', 'Return the tangent of an angle in radians.'],
  ['asin', '(value: f64) -> f64', 'Return the inverse sine in radians.'],
  ['acos', '(value: f64) -> f64', 'Return the inverse cosine in radians.'],
  ['atan', '(value: f64) -> f64', 'Return the inverse tangent in radians.'],
  ['atan2', '(y: f64, x: f64) -> f64', 'Return the four-quadrant inverse tangent.'],
  ['pow', '(base: f64, exponent: f64) -> f64', 'Raise a float to a float power.'],
  ['fmod', '(value: f64, divisor: f64) -> f64', 'Return the floating-point remainder.'],
  ['ln', '(value: f64) -> f64', 'Return the natural logarithm.'],
  ['log2', '(value: f64) -> f64', 'Return the base-2 logarithm.'],
  ['log10', '(value: f64) -> f64', 'Return the base-10 logarithm.'],
  ['floor', '(value: f64) -> f64', 'Round down to the nearest integer value.'],
  ['ceil', '(value: f64) -> f64', 'Round up to the nearest integer value.'],
  ['round', '(value: f64) -> f64', 'Round to the nearest integer value.'],
  ['trunc', '(value: f64) -> f64', 'Remove the fractional part.'],
  ['exp', '(value: f64) -> f64', 'Return e raised to a float power.'],
  ['tanh', '(value: f64) -> f64', 'Return the hyperbolic tangent.'],
  ['sigmoid', '(value: f64) -> f64', 'Return the logistic sigmoid.'],
  ['abs', '(value: i64 | f64) -> same type', 'Return the absolute value.'],
  ['min', '(left: T, right: T) -> T', 'Return the smaller of two numbers.'],
  ['max', '(left: T, right: T) -> T', 'Return the larger of two numbers.'],
  ['clamp', '(value: T, lower: T, upper: T) -> T', 'Restrict a number to an inclusive range.'],
];

const KEYWORDS = [
  ['fn', 'Declare a function.'], ['def', 'Declare a function.'],
  ['let', 'Declare a local variable.'], ['if', 'Start a conditional block.'],
  ['elif', 'Add another condition to an if block.'], ['else', 'Start the fallback branch of a conditional.'],
  ['while', 'Repeat a block while its condition is true.'], ['for', 'Iterate over an integer range.'],
  ['in', 'Introduce the value or range iterated by a for loop.'], ['return', 'Return from the current function.'],
  ['break', 'Exit the innermost loop.'], ['continue', 'Skip to the next loop iteration.'],
  ['import', 'Import a package or sibling module.'], ['as', 'Choose a local alias for an import.'],
  ['and', 'Boolean conjunction.'], ['or', 'Boolean disjunction.'], ['not', 'Boolean negation.'],
  ['True', 'Boolean true literal.'], ['False', 'Boolean false literal.'],
  ['true', 'Boolean true literal.'], ['false', 'Boolean false literal.'],
];
const TYPES = ['i64', 'f64', 'bool', 'str', 'unit'];
const STATEMENT_SNIPPETS = [
  ['function', 'fn ${1:name}(${2:parameters})${3: -> unit}:\n    $0', 'Function declaration'],
  ['def', 'def ${1:name}(${2:parameters})${3: -> unit}:\n    $0', 'Function declaration'],
  ['if', 'if ${1:condition}:\n    $0', 'If block'],
  ['elif', 'elif ${1:condition}:\n    $0', 'Else-if block'],
  ['else', 'else:\n    $0', 'Else block'],
  ['for', 'for ${1:item} in ${2:0}..${3:end}:\n    $0', 'Integer range loop'],
  ['while', 'while ${1:condition}:\n    $0', 'While loop'],
];

let languageClient;

function startLanguageServer() {
  const config = vscode.workspace.getConfiguration('gold');
  const executable = String(config.get('meltPath', 'melt')).trim() || 'melt';
  const env = { ...process.env };
  const userSpace = String(config.get('userSpace', '')).trim();
  if (userSpace) env.MELT_USERSPACE = userSpace;
  languageClient = new LanguageClient('gold', 'Gold Language Server', {
    command: executable,
    args: ['lsp'],
    options: { env, shell: false, windowsHide: true },
  }, {
    documentSelector: [{ scheme: 'file', language: LANGUAGE }],
    synchronize: { configurationSection: 'gold' },
    outputChannelName: 'Gold Language Server',
  });
  void languageClient.start().catch((error) => {
    vscode.window.showErrorMessage(`Gold IntelliSense could not start Melt at "${executable}": ${error.message}`);
  });
}

function activate(context) {
  const diagnostics = vscode.languages.createDiagnosticCollection('gold');
  const output = vscode.window.createOutputChannel('Gold');
  const pendingChecks = new Map();
  const runningChecks = new Map();
  const diagnosticTargets = new Map();
  const config = () => vscode.workspace.getConfiguration('gold');
  let indexCache;
  let indexPromise;

  const invalidateIndex = () => {
    indexCache = undefined;
    indexPromise = undefined;
  };

  const checkDocument = (document) => {
    if (document.languageId !== LANGUAGE || document.isClosed || document.uri.scheme !== 'file') return;
    const key = document.uri.toString();
    const previous = pendingChecks.get(key);
    if (previous) clearTimeout(previous);
    const oldProcess = runningChecks.get(key);
    if (oldProcess) {
      try { oldProcess.kill(); } catch (_) { /* process may have exited */ }
      runningChecks.delete(key);
    }
    const delay = Math.max(100, Number(config().get('diagnosticDelay', 450)) || 450);
    pendingChecks.set(key, setTimeout(() => {
      pendingChecks.delete(key);
      void runCheck(document);
    }, delay));
  };

  const cancelCheck = (document) => {
    const key = document.uri.toString();
    const timer = pendingChecks.get(key);
    if (timer) clearTimeout(timer);
    pendingChecks.delete(key);
    const process = runningChecks.get(key);
    if (process) {
      try { process.kill(); } catch (_) { /* process may have exited */ }
      runningChecks.delete(key);
    }
  };

  async function runCheck(document) {
    if (document.isClosed) return;
    const executable = String(config().get('meltPath', 'melt')).trim() || 'melt';
    const sourcePath = document.uri.fsPath;
    const tempPath = path.join(path.dirname(sourcePath), `.gold-vscode-${process.pid}-${Date.now()}.${path.extname(sourcePath).slice(1) || 'gold'}`);
    let checkPath = sourcePath;
    try {
      // A neighboring temporary source preserves Gold.toml and sibling-module resolution
      // while allowing Melt to check unsaved editor contents.
      await fs.promises.writeFile(tempPath, document.getText(), 'utf8');
      checkPath = tempPath;
    } catch (error) {
      output.appendLine(`Could not create a temporary source file for ${sourcePath}: ${error.message}`);
    }

    const childEnv = { ...process.env };
    const userSpace = String(config().get('userSpace', '')).trim();
    if (userSpace) childEnv.MELT_USERSPACE = userSpace;
    const child = childProcess.spawn(executable, ['check', checkPath], {
      cwd: vscode.workspace.getWorkspaceFolder(document.uri)?.uri.fsPath || path.dirname(sourcePath),
      env: childEnv,
      windowsHide: true,
      shell: false,
    });
    const key = document.uri.toString();
    runningChecks.set(key, child);
    let stdout = '';
    let stderr = '';
    child.stdout.setEncoding('utf8');
    child.stderr.setEncoding('utf8');
    child.stdout.on('data', (chunk) => { stdout += chunk; });
    child.stderr.on('data', (chunk) => { stderr += chunk; });
    child.on('error', (error) => {
      if (runningChecks.get(key) !== child) return;
      runningChecks.delete(key);
      void fs.promises.unlink(tempPath).catch(() => {});
      for (const uri of diagnosticTargets.get(key) || []) {
        if (uri.toString() !== document.uri.toString()) diagnostics.delete(uri);
      }
      diagnosticTargets.delete(key);
      if (error.code === 'ENOENT') {
        diagnostics.set(document.uri, []);
        output.appendLine(`Cannot start Melt at "${executable}". Install Melt or set gold.meltPath in VS Code settings.`);
        return;
      }
      output.appendLine(`Melt check failed: ${error.message}`);
    });
    child.on('close', async (code) => {
      try { await fs.promises.unlink(tempPath); } catch (_) { /* temp file may not have been created */ }
      if (runningChecks.get(key) !== child) return;
      runningChecks.delete(key);
      for (const uri of diagnosticTargets.get(key) || []) {
        if (uri.toString() !== document.uri.toString()) diagnostics.delete(uri);
      }
      diagnosticTargets.delete(key);
      if (document.isClosed) return;
      const text = `${stdout}\n${stderr}`.trim();
      if (code === 0) {
        diagnostics.set(document.uri, []);
        diagnosticTargets.set(key, [document.uri]);
        return;
      }
      const parsed = parseDiagnostics(text, document, checkPath);
      if (!parsed.has(document.uri.toString())) parsed.set(document.uri.toString(), { uri: document.uri, items: [] });
      for (const { uri, items } of parsed.values()) diagnostics.set(uri, items);
      diagnosticTargets.set(key, [...parsed.values()].map(({ uri }) => uri));
      if (![...parsed.values()].some(({ items }) => items.length > 0) && text) {
        output.appendLine(text);
        output.appendLine(`Melt check exited with code ${code}.`);
      }
    });
  }

  context.subscriptions.push(
    diagnostics,
    output,
    vscode.commands.registerCommand('gold.checkFile', () => {
      const editor = vscode.window.activeTextEditor;
      if (editor?.document.languageId === LANGUAGE) {
        void runCheck(editor.document);
      } else {
        void vscode.window.showInformationMessage('Open a Gold file to check it.');
      }
    }),
    vscode.commands.registerCommand('gold.restartIntelliSense', () => {
      invalidateIndex();
      if (languageClient) void languageClient.restart();
      for (const document of vscode.workspace.textDocuments) checkDocument(document);
      void vscode.window.showInformationMessage('Gold IntelliSense refreshed.');
    }),
    vscode.workspace.onDidChangeTextDocument((event) => {
      invalidateIndex();
      cancelCheck(event.document);
      if (config().get('diagnosticsOnType', true)) checkDocument(event.document);
      else diagnostics.set(event.document.uri, []);
    }),
    vscode.workspace.onDidOpenTextDocument((document) => {
      invalidateIndex();
      if (config().get('diagnosticsOnType', true)) checkDocument(document);
    }),
    vscode.workspace.onDidSaveTextDocument((document) => {
      if (!config().get('diagnosticsOnType', true)) void runCheck(document);
    }),
    vscode.workspace.onDidCloseTextDocument((document) => {
      const key = document.uri.toString();
      if (pendingChecks.has(key)) clearTimeout(pendingChecks.get(key));
      pendingChecks.delete(key);
      runningChecks.get(key)?.kill();
      runningChecks.delete(key);
      diagnostics.delete(document.uri);
      invalidateIndex();
    }),
    vscode.workspace.onDidChangeConfiguration((event) => {
      if (event.affectsConfiguration('gold')) {
        for (const document of vscode.workspace.textDocuments) checkDocument(document);
      }
    }),
  );
  startLanguageServer();
  if (config().get('diagnosticsOnType', true)) {
    for (const document of vscode.workspace.textDocuments) checkDocument(document);
  }
}

async function deactivate() {
  if (languageClient) await languageClient.stop();
}

function parseDiagnostics(text, document, checkedPath) {
  const result = new Map();
  const pattern = /error\[([^\]]+)\]: ([^\r\n]+)(?:\r?\n\s*-->\s*(.+?):(\d+):(\d+))?/g;
  for (const match of text.matchAll(pattern)) {
    let uri = document.uri;
    if (match[3]) {
      const reportedPath = path.resolve(match[3]);
      const sourcePath = path.resolve(document.uri.fsPath);
      const temporaryPath = path.resolve(checkedPath);
      if (reportedPath !== sourcePath && reportedPath !== temporaryPath) {
        try { uri = vscode.Uri.file(reportedPath); } catch (_) { uri = document.uri; }
      }
    }
    let line = Math.max(0, Number(match[4] || 1) - 1);
    let column = Math.max(0, Number(match[5] || 1) - 1);
    const openDocument = vscode.workspace.textDocuments.find((item) => item.uri.toString() === uri.toString());
    let lineText = '';
    if (uri.toString() === document.uri.toString()) {
      line = Math.min(line, Math.max(0, document.lineCount - 1));
      lineText = document.lineAt(line).text;
    } else if (openDocument) {
      line = Math.min(line, Math.max(0, openDocument.lineCount - 1));
      lineText = openDocument.lineAt(line).text;
    }
    column = Math.min(column, lineText.length);
    const range = new vscode.Range(line, column, line, Math.min(column + 1, lineText.length));
    const diagnostic = new vscode.Diagnostic(range, match[2], vscode.DiagnosticSeverity.Error);
    diagnostic.code = match[1];
    diagnostic.source = 'Melt';
    const key = uri.toString();
    if (!result.has(key)) result.set(key, { uri, items: [] });
    result.get(key).items.push(diagnostic);
  }
  return result;
}

function maskSource(text) {
  let result = '';
  let inString = false;
  let escaped = false;
  let inComment = false;
  for (let i = 0; i < text.length; i += 1) {
    const char = text[i];
    if (char === '\n') {
      result += '\n';
      inComment = false;
      continue;
    }
    if (inComment) { result += ' '; continue; }
    if (inString) {
      result += ' ';
      if (escaped) escaped = false;
      else if (char === '\\') escaped = true;
      else if (char === '"') inString = false;
      continue;
    }
    if (char === '#') { result += ' '; inComment = true; }
    else if (char === '"') { result += ' '; inString = true; }
    else result += char;
  }
  return result;
}

function scanFunctions(text, uri) {
  const originalLines = text.split(/\r?\n/);
  const codeLines = maskSource(text).split(/\r?\n/);
  const functions = [];
  for (let line = 0; line < codeLines.length; line += 1) {
    const match = codeLines[line].match(/^\s*(?:fn|def)\s+([A-Za-z_]\w*)\s*\(([^)]*)\)\s*(?:->\s*([^:]+))?\s*:/);
    if (!match) continue;
    const nameColumn = codeLines[line].indexOf(match[1]);
    const parameters = match[2].trim();
    const signature = `${match[1]}(${parameters})${match[3] ? ` -> ${match[3].trim()}` : ''}`;
    functions.push({
      name: match[1], signature, detail: `fn ${signature}`, uri,
      range: new vscode.Range(line, nameColumn, line, nameColumn + match[1].length),
    });
  }
  return functions;
}

function packageAliases(manifestText) {
  const aliases = new Map();
  const packageName = manifestText.match(/^\s*name\s*=\s*["']([^"']+)["']/m)?.[1];
  if (packageName) aliases.set(packageName, []);
  const blocks = manifestText.split(/^\s*\[\[native\.function\]\]\s*$/m).slice(1);
  for (const block of blocks) {
    const name = block.match(/^\s*name\s*=\s*["']([^"']+)["']/m)?.[1];
    if (!name) continue;
    const paramsText = block.match(/^\s*params\s*=\s*(\[[^\r\n]*\])/m)?.[1] || '[]';
    let params = [];
    try { params = JSON.parse(paramsText); } catch (_) { /* malformed manifest: keep the completion useful */ }
    const returns = block.match(/^\s*returns\s*=\s*["']([^"']+)["']/m)?.[1];
    const namesText = block.match(/^\s*names\s*=\s*(\[[^\r\n]*\])/m)?.[1] || '[]';
    let names = [];
    try { names = JSON.parse(namesText); } catch (_) { /* same as above */ }
    const symbol = { name, signature: `${name}(${params.map((p, i) => `arg${i + 1}: ${p}`).join(', ')})${returns ? ` -> ${returns}` : ''}`, detail: 'Native package function' };
    for (const alias of names) {
      if (!aliases.has(alias)) aliases.set(alias, []);
      aliases.get(alias).push(symbol);
    }
    if (packageName && names.length === 0) aliases.get(packageName).push(symbol);
  }
  return aliases;
}

async function projectIndex() {
  if (indexPromise) return indexPromise;
  indexPromise = buildProjectIndex();
  indexCache = await indexPromise;
  return indexCache;
}

async function buildProjectIndex() {
  const functions = new Map();
  const packages = new Map();
  const addSourcePackageFunction = (symbol) => {
    if (!symbol.packageName) return;
    if (!packages.has(symbol.packageName)) packages.set(symbol.packageName, []);
    const entries = packages.get(symbol.packageName);
    if (entries.some((entry) => entry.name === symbol.name && entry.detail === symbol.detail)) return;
    entries.push({ name: symbol.name, signature: symbol.signature, detail: symbol.detail });
  };
  const seenManifests = new Set();
  const addManifest = async (manifestPath) => {
    const key = path.resolve(manifestPath).toLowerCase();
    if (seenManifests.has(key)) return;
    seenManifests.add(key);
    try {
      const text = await fs.promises.readFile(manifestPath, 'utf8');
      for (const [name, symbols] of packageAliases(text)) {
        if (!packages.has(name)) packages.set(name, []);
        packages.get(name).push(...symbols);
      }
    } catch (_) { /* malformed or inaccessible dependency manifest */ }
  };
  const folders = vscode.workspace.workspaceFolders || [];
  for (const folder of folders) {
    let goldFiles = [];
    let manifests = [];
    try {
      goldFiles = await vscode.workspace.findFiles(new vscode.RelativePattern(folder, '**/*.{gold,gld}'), '**/{.git,.melt,target}/**', 1500);
      manifests = await vscode.workspace.findFiles(new vscode.RelativePattern(folder, '**/Gold.toml'), '**/{.git,.melt,target}/**', 400);
    } catch (_) { /* the active file still receives local completions */ }
    const manifestRoots = [];
    for (const manifest of manifests) {
      try {
        const manifestText = await fs.promises.readFile(manifest.fsPath, 'utf8');
        const name = manifestText.match(/^\s*name\s*=\s*["']([^"']+)["']/m)?.[1];
        if (name) manifestRoots.push({ root: path.dirname(manifest.fsPath), name });
      } catch (_) { /* an inaccessible manifest is not useful for symbol lookup */ }
    }
    for (const uri of goldFiles) {
      try {
        const open = vscode.workspace.textDocuments.find((doc) => doc.uri.toString() === uri.toString());
        const text = open ? open.getText() : await fs.promises.readFile(uri.fsPath, 'utf8');
        const roots = manifestRoots
          .filter((item) => uri.fsPath === item.root || uri.fsPath.startsWith(`${item.root}${path.sep}`))
          .sort((left, right) => right.root.length - left.root.length);
        const stem = path.basename(uri.fsPath, path.extname(uri.fsPath));
        for (const symbol of scanFunctions(text, uri)) {
          symbol.packageName = roots[0]?.name;
          symbol.moduleNames = [stem];
          if (stem === 'mod') symbol.moduleNames.push(path.basename(path.dirname(uri.fsPath)));
          addSourcePackageFunction(symbol);
          if (!functions.has(symbol.name)) functions.set(symbol.name, []);
          functions.get(symbol.name).push(symbol);
        }
      } catch (_) { /* unreadable generated or ignored file */ }
    }
    for (const manifest of manifests) await addManifest(manifest.fsPath);

    // Melt's first-party native packages are embedded in the compiler. Index
    // their checked-in manifests when working in the compiler repository.
    for (const dirName of ['packages', 'forge_package']) {
      const packageRoot = path.join(folder.uri.fsPath, dirName);
      try {
        for (const child of await fs.promises.readdir(packageRoot, { withFileTypes: true })) {
          if (child.isDirectory()) await addManifest(path.join(packageRoot, child.name, 'Gold.toml'));
        }
      } catch (_) { /* most Gold projects need not have this directory */ }
    }
  }
  const configuredUserSpace = String(vscode.workspace.getConfiguration('gold').get('userSpace', '')).trim()
    || process.env.MELT_USERSPACE;
  const userSpaceRoot = configuredUserSpace
    ? path.resolve(configuredUserSpace)
    : path.join(os.homedir(), '.gold');
  const userPackages = path.join(userSpaceRoot, 'forge_package');
  const indexPackageSources = async (packageRoot, packageName) => {
    const pending = [packageRoot];
    let fileCount = 0;
    while (pending.length && fileCount < 1000) {
      const directory = pending.pop();
      let children;
      try { children = await fs.promises.readdir(directory, { withFileTypes: true }); }
      catch (_) { continue; }
      for (const child of children) {
        if (child.isDirectory()) {
          if (!['.git', '.melt', 'target', 'forge_package'].includes(child.name)) {
            pending.push(path.join(directory, child.name));
          }
          continue;
        }
        if (!child.isFile() || !/\.(?:gold|gld)$/i.test(child.name)) continue;
        fileCount += 1;
        const sourcePath = path.join(directory, child.name);
        try {
          const text = await fs.promises.readFile(sourcePath, 'utf8');
          const uri = vscode.Uri.file(sourcePath);
          const stem = path.basename(sourcePath, path.extname(sourcePath));
          for (const symbol of scanFunctions(text, uri)) {
            symbol.packageName = packageName;
            symbol.moduleNames = [stem, packageName];
            addSourcePackageFunction(symbol);
            if (!functions.has(symbol.name)) functions.set(symbol.name, []);
            functions.get(symbol.name).push(symbol);
          }
        } catch (_) { /* unreadable package source */ }
        if (fileCount >= 1000) break;
      }
    }
  };
  try {
    for (const child of await fs.promises.readdir(userPackages, { withFileTypes: true })) {
      if (!child.isDirectory()) continue;
      const packageRoot = path.join(userPackages, child.name);
      await addManifest(path.join(packageRoot, 'Gold.toml'));
      await indexPackageSources(packageRoot, child.name);
    }
  } catch (_) { /* optional user package store */ }
  for (const document of vscode.workspace.textDocuments) {
    if (document.languageId !== LANGUAGE) continue;
    for (const symbol of scanFunctions(document.getText(), document.uri)) {
      const list = functions.get(symbol.name) || [];
      const existing = list.findIndex((item) => item.uri.toString() === symbol.uri.toString());
      if (existing >= 0) list[existing] = symbol;
      else list.push(symbol);
      functions.set(symbol.name, list);
    }
  }
  return { functions, packages };
}

function importedPackages(text) {
  const result = new Map();
  for (const match of maskSource(text).matchAll(/^\s*import\s+([A-Za-z_]\w*)(?:\s+as\s+([A-Za-z_]\w*))?\s*$/gm)) {
    result.set(match[2] || match[1], match[1]);
  }
  return result;
}

function isImportedSymbol(symbol, imports) {
  for (const [alias, moduleName] of imports) {
    if (symbol.packageName === moduleName || symbol.moduleNames?.includes(moduleName) || alias === symbol.packageName) return true;
  }
  return false;
}

function variableSymbols(text) {
  const lines = maskSource(text).split(/\r?\n/);
  const symbols = new Map();
  for (let line = 0; line < lines.length; line += 1) {
    const match = lines[line].match(/^\s*(?:let\s+)?([A-Za-z_]\w*)\s*:\s*(\[[^\]]+\]|[A-Za-z_]\w*)\s*=/)
      || lines[line].match(/^\s*let\s+([A-Za-z_]\w*)\s*=/)
      || lines[line].match(/^\s*for\s+([A-Za-z_]\w*)\s+in\b/);
    if (match) symbols.set(match[1], { type: match[2] || (lines[line].includes('for ') ? 'i64' : 'inferred'), line });
  }
  return symbols;
}

function completionProvider() {
  return {
    async provideCompletionItems(document, position) {
      const text = document.getText();
      const linePrefix = document.lineAt(position.line).text.slice(0, position.character);
      const index = await projectIndex();
      const imports = importedPackages(text);
      const namespace = linePrefix.match(/\b([A-Za-z_]\w*)\.$/);
      const items = [];
      if (namespace) {
        const packageName = imports.get(namespace[1]);
        if (!packageName) return items;
        const entries = index.packages.get(packageName) || index.packages.get(namespace[1]) || [];
        for (const symbol of entries) {
          const item = new vscode.CompletionItem(symbol.name, vscode.CompletionItemKind.Function);
          item.detail = `${namespace[1]}.${symbol.signature}`;
          item.documentation = symbol.detail;
          item.insertText = `${symbol.name}(`;
          item.command = { command: 'editor.action.triggerParameterHints', title: 'Show parameters' };
          items.push(item);
        }
        return items;
      }

      for (const [name, signature, description] of BUILTINS) {
        const item = new vscode.CompletionItem(name, vscode.CompletionItemKind.Function);
        item.detail = `${name}${signature}`;
        item.documentation = description;
        item.insertText = `${name}(`;
        item.command = { command: 'editor.action.triggerParameterHints', title: 'Show parameters' };
        items.push(item);
      }
      for (const [word, description] of KEYWORDS) {
        const kind = TYPES.includes(word) ? vscode.CompletionItemKind.TypeParameter : vscode.CompletionItemKind.Keyword;
        const item = new vscode.CompletionItem(word, kind);
        item.documentation = description;
        items.push(item);
      }
      for (const type of TYPES) {
        const item = new vscode.CompletionItem(type, vscode.CompletionItemKind.TypeParameter);
        item.detail = 'Gold primitive type';
        items.push(item);
      }
      for (const [name, symbols] of index.functions) {
        for (const symbol of symbols) {
          if (symbol.uri.toString() !== document.uri.toString() && !isImportedSymbol(symbol, imports)) continue;
          const item = new vscode.CompletionItem(name, vscode.CompletionItemKind.Function);
          item.detail = symbol.detail;
          item.documentation = new vscode.MarkdownString(`[Open definition](${symbol.uri.toString()}#${symbol.range.start.line + 1})`);
          item.insertText = `${name}(`;
          item.command = { command: 'editor.action.triggerParameterHints', title: 'Show parameters' };
          items.push(item);
        }
      }
      for (const [name, variable] of variableSymbols(text)) {
        const item = new vscode.CompletionItem(name, vscode.CompletionItemKind.Variable);
        item.detail = `local variable: ${variable.type}`;
        items.push(item);
      }
      for (const [, snippet, detail] of STATEMENT_SNIPPETS) {
        const item = new vscode.CompletionItem(detail, vscode.CompletionItemKind.Snippet);
        item.insertText = new vscode.SnippetString(snippet);
        item.detail = 'Gold block';
        item.sortText = `z-${detail}`;
        items.push(item);
      }
      return items;
    },
  };
}

function hoverProvider() {
  return {
    async provideHover(document, position) {
      const wordRange = document.getWordRangeAtPosition(position, /[A-Za-z_]\w*/);
      if (!wordRange) return undefined;
      const name = document.getText(wordRange);
      const builtin = BUILTINS.find(([word]) => word === name);
      if (builtin) return new vscode.Hover(new vscode.MarkdownString(`**Gold builtin**\n\n\`${name}${builtin[1]}\`\n\n${builtin[2]}`), wordRange);
      const keyword = KEYWORDS.find(([word]) => word === name);
      if (keyword) return new vscode.Hover(new vscode.MarkdownString(`**Gold keyword**\n\n${keyword[1]}`), wordRange);
      if (TYPES.includes(name)) return new vscode.Hover(new vscode.MarkdownString(`**Gold type**\n\n\`${name}\``), wordRange);
      const text = document.getText();
      const local = scanFunctions(text, document.uri).find((symbol) => symbol.name === name);
      if (local) return new vscode.Hover(new vscode.MarkdownString(`\`\`\`gold\n${local.detail}\n\`\`\``), wordRange);
      const localVariable = variableSymbols(text).get(name);
      if (localVariable) return new vscode.Hover(new vscode.MarkdownString(`\`${name}: ${localVariable.type}\` — local variable`), wordRange);
      const index = await projectIndex();
      const candidates = index.functions.get(name) || [];
      if (candidates.length) return new vscode.Hover(new vscode.MarkdownString(`\`\`\`gold\n${candidates[0].detail}\n\`\`\``), wordRange);
      const imports = importedPackages(text);
      const linePrefix = document.lineAt(position.line).text.slice(0, wordRange.start.character);
      const namespace = linePrefix.match(/\b([A-Za-z_]\w*)\.$/);
      if (namespace) {
        const packageName = imports.get(namespace[1]);
        const symbol = (index.packages.get(packageName) || index.packages.get(namespace[1]) || []).find((entry) => entry.name === name);
        if (symbol) return new vscode.Hover(new vscode.MarkdownString(`\`\`\`gold\n${namespace[1]}.${symbol.signature}\n\`\`\`\n\n${symbol.detail}`), wordRange);
      }
      return undefined;
    },
  };
}

function definitionProvider() {
  return {
    async provideDefinition(document, position) {
      const wordRange = document.getWordRangeAtPosition(position, /[A-Za-z_]\w*/);
      if (!wordRange) return undefined;
      const name = document.getText(wordRange);
      const local = scanFunctions(document.getText(), document.uri).find((symbol) => symbol.name === name);
      if (local) return new vscode.Location(local.uri, local.range);
      const index = await projectIndex();
      const candidates = index.functions.get(name) || [];
      const imports = importedPackages(document.getText());
      const selected = candidates.find((symbol) => symbol.uri.toString() === document.uri.toString())
        || candidates.find((symbol) => isImportedSymbol(symbol, imports))
        || candidates[0];
      return selected ? new vscode.Location(selected.uri, selected.range) : undefined;
    },
  };
}

function documentSymbolProvider() {
  return {
    provideDocumentSymbols(document) {
      const symbols = [];
      const source = maskSource(document.getText()).split(/\r?\n/);
      const original = document.getText().split(/\r?\n/);
      for (let line = 0; line < source.length; line += 1) {
        const fn = source[line].match(/^\s*(?:fn|def)\s+([A-Za-z_]\w*)\s*\(([^)]*)\)\s*(?:->\s*([^:]+))?\s*:/);
        if (fn) {
          const start = source[line].indexOf(fn[1]);
          const range = new vscode.Range(line, start, line, original[line].length);
          symbols.push(new vscode.DocumentSymbol(fn[1], `(${fn[2]})${fn[3] ? ` -> ${fn[3].trim()}` : ''}`, vscode.SymbolKind.Function, range, new vscode.Range(line, start, line, start + fn[1].length)));
          continue;
        }
        const variable = source[line].match(/^\s*(?:let\s+)?([A-Za-z_]\w*)\s*:\s*(\[[^\]]+\]|[A-Za-z_]\w*)\s*=/);
        if (variable) {
          const start = source[line].indexOf(variable[1]);
          const range = new vscode.Range(line, start, line, original[line].length);
          symbols.push(new vscode.DocumentSymbol(variable[1], variable[2], vscode.SymbolKind.Variable, range, new vscode.Range(line, start, line, start + variable[1].length)));
        }
      }
      return symbols;
    },
  };
}

function signatureHelpProvider() {
  return {
    async provideSignatureHelp(document, position) {
      const before = document.getText(new vscode.Range(new vscode.Position(0, 0), position));
      const call = before.match(/([A-Za-z_]\w*(?:\.[A-Za-z_]\w*)?)\s*\(([^()]*)$/);
      if (!call) return undefined;
      const nameParts = call[1].split('.');
      const name = nameParts[nameParts.length - 1];
      const index = await projectIndex();
      let signature;
      let docs;
      const builtin = BUILTINS.find(([word]) => word === name);
      if (builtin) {
        signature = `${name}${builtin[1]}`;
        docs = builtin[2];
      } else {
        const local = scanFunctions(document.getText(), document.uri).find((symbol) => symbol.name === name);
        const project = (index.functions.get(name) || [])[0];
        const symbol = local || project;
        if (symbol) signature = symbol.signature;
        else {
          const imports = importedPackages(document.getText());
          const packageName = nameParts.length > 1 ? imports.get(nameParts[0]) : undefined;
          const packaged = (index.packages.get(packageName) || []).find((entry) => entry.name === name);
          if (packaged) { signature = packaged.signature; docs = packaged.detail; }
        }
      }
      if (!signature) return undefined;
      const signatureInfo = new vscode.SignatureInformation(signature, docs);
      const parameters = signature.match(/\((.*)\)/)?.[1] || '';
      signatureInfo.parameters = parameters.trim() ? parameters.split(',').map((parameter) => new vscode.ParameterInformation(parameter.trim())) : [];
      const help = new vscode.SignatureHelp();
      help.signatures = [signatureInfo];
      help.activeSignature = 0;
      help.activeParameter = Math.max(0, (call[2].match(/,/g) || []).length);
      return help;
    },
  };
}

module.exports = { activate, deactivate };
