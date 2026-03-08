document.addEventListener('DOMContentLoaded', function() {
    initializeActivityBar();
    initializeTabs();
    initializeBottomTabs();
    initializeTime();
    initializeSendFunctionality();
    initializeCommandHistory();
    initializeCommandList();
    document.querySelectorAll('.send-section').forEach(loadHistoryFromStorage);
    initializeSerialList();
    initializeReceiveActions();
    initializeReceiveFilters();
    initializeBottomLogActions();
    initializeConfigButtons();
    initializeSerialEvents();
    initializeLifecycleCleanup();
    refreshSerialList();
    if (!tauriInvoke) {
        startSimulatedData();
    }
});

const LOOP_INTERVAL_MS = 1000;
const MAX_BUFFER_LINES = 10000;
const loopSendTimers = new Map();
const HISTORY_STORAGE_PREFIX = "serial-history-";
const tauriInvoke = window.__TAURI__?.core?.invoke || window.__TAURI__?.tauri?.invoke;
const portHandles = new Map();
function initializeSerialEvents() {
    const listen = window.__TAURI__?.event?.listen;
    if (!listen) {
        return;
    }

    listen('serial-data', event => {
        const payload = event?.payload;
        if (!payload) {
            return;
        }

        const receiveArea = getReceiveAreaForPort(payload.port);
        if (receiveArea) {
            addDataLine(receiveArea, 'RX', formatReceivedPayload(payload), formatTimestampMs(payload.timestamp_ms));
        }
    });
}

function getReceiveAreaForPort(portName) {
    if (!portName) {
        return document.querySelector('.tab-content.active .receive-area');
    }

    const tabId = portName.toLowerCase();
    const content = document.getElementById('content-' + tabId);
    if (content) {
        return content.querySelector('.receive-area');
    }

    return document.querySelector('.tab-content.active .receive-area');
}

function invokeCommand(command, payload) {
    if (!tauriInvoke) {
        return Promise.resolve(null);
    }
    return tauriInvoke(command, payload);
}

function getSelectedPortName(item) {
    const selected = item || document.querySelector('.serial-item.selected');
    return selected?.querySelector('.serial-name')?.textContent ?? '';
}

function getPortParams() {
    const configSection = document.querySelector('.panel-section .config-grid');
    if (!configSection) {
        return {
            baud_rate: 115200,
            data_bits: 8,
            stop_bits: 1.0,
            parity: 'None',
            flow_control: 'None',
            read_timeout_ms: 200
        };
    }

    const selects = configSection.querySelectorAll('select');
    const inputs = configSection.querySelectorAll('input');

    const baudRate = parseInt(selects[0]?.value ?? '115200', 10);
    const dataBits = parseInt(selects[1]?.value ?? '8', 10);
    const stopBits = parseFloat(selects[2]?.value ?? '1');
    const parity = selects[3]?.value ?? 'None';
    const flowControl = selects[4]?.value ?? 'None';
    const timeout = parseInt(inputs[0]?.value ?? '200', 10);

    return {
        baud_rate: Number.isNaN(baudRate) ? 115200 : baudRate,
        data_bits: Number.isNaN(dataBits) ? 8 : dataBits,
        stop_bits: Number.isNaN(stopBits) ? 1.0 : stopBits,
        parity,
        flow_control: flowControl,
        read_timeout_ms: Number.isNaN(timeout) ? 200 : timeout
    };
}

async function openSelectedPort(selectedItem) {
    const port = getSelectedPortName(selectedItem);
    if (!port || !tauriInvoke) {
        return false;
    }

    try {
        const response = await invokeCommand('open_port', { port, params: getPortParams() });
        if (response?.handle) {
            portHandles.set(port, response.handle);
            return true;
        }
    } catch (error) {
        console.warn('open_port failed', error);
    }

    return false;
}

async function closeSelectedPort(selectedItem) {
    const port = getSelectedPortName(selectedItem);
    if (!port || !tauriInvoke) {
        return false;
    }

    const handle = portHandles.get(port) || port;
    try {
        await invokeCommand('close_port', { handle });
        portHandles.delete(port);
        return true;
    } catch (error) {
        console.warn('close_port failed', error);
    }

    return false;
}

function sendToBackend(payload, encoding) {
    if (!tauriInvoke) {
        return;
    }

    const port = getSelectedPortName();
    const handle = portHandles.get(port);
    if (!handle) {
        return;
    }

    const request = encoding ? { handle, data: payload, encoding } : { handle, data: payload };
    invokeCommand('write_data', request).catch(error => {
        console.warn('write_data failed', error);
    });
}

function initializeActivityBar() {
    const activityItems = document.querySelectorAll('.activity-item');
    const sidebarPanels = document.querySelectorAll('.sidebar-panel');

    activityItems.forEach(item => {
        item.addEventListener('click', function() {
            const panelId = this.getAttribute('data-panel');

            activityItems.forEach(i => i.classList.remove('active'));
            this.classList.add('active');

            sidebarPanels.forEach(panel => {
                panel.classList.remove('active');
                if (panel.id === 'panel-' + panelId) {
                    panel.classList.add('active');
                }
            });
        });
    });
}

function initializeTabs() {
    const tabsContainer = document.querySelector('.tabs');
    const tabAdd = document.querySelector('.tab-add');

    if (!tabsContainer) {
        return;
    }

    tabsContainer.addEventListener('click', async function(event) {
        const closeBtn = event.target.closest('.tab-close');
        if (closeBtn) {
            event.stopPropagation();
            const tab = closeBtn.closest('.tab');
            const tabId = tab.getAttribute('data-tab');

            if (tab.classList.contains('active')) {
                const otherTab = Array.from(document.querySelectorAll('.tab')).find(t => t !== tab && t.classList.contains('tab'));
                if (otherTab) {
                    setActiveTab(otherTab.getAttribute('data-tab'));
                }
            }

            tab.remove();
            const content = document.getElementById('content-' + tabId);
            if (content) {
                stopLoopTimersForTab(content);
                content.remove();
            }
            await closePortForTab(tabId);
            return;
        }

        const tab = event.target.closest('.tab');
        if (!tab) {
            return;
        }

        setActiveTab(tab.getAttribute('data-tab'));
    });

    if (tabAdd) {
        tabAdd.addEventListener('click', function() {
            const newIndex = document.querySelectorAll('.tab').length + 1;
            const newTabId = 'com' + newIndex;
            const newTabTitle = 'COM' + newIndex + ' - 串口通信';
            const newTab = createTab(newTabId, newTabTitle, 'Waiting for connection...');
            setActiveTab(newTab.getAttribute('data-tab'));
        });
    }
}

function setActiveTab(tabId) {
    document.querySelectorAll('.tab').forEach(tab => {
        tab.classList.toggle('active', tab.getAttribute('data-tab') === tabId);
    });

    document.querySelectorAll('.tab-content').forEach(content => {
        content.classList.toggle('active', content.id === 'content-' + tabId);
    });
}

function createTab(tabId, title, initialMessage) {
    const tabsContainer = document.querySelector('.tabs');
    const tabAdd = document.querySelector('.tab-add');
    const editorArea = document.querySelector('.editor-area');

    const newTab = document.createElement('div');
    newTab.className = 'tab';
    newTab.setAttribute('data-tab', tabId);
    newTab.innerHTML = `
        <span class="tab-title">${title}</span>
        <span class="tab-close">×</span>
    `;

    const templateContent = document.querySelector('.tab-content');
    const newContent = templateContent ? templateContent.cloneNode(true) : document.createElement('div');
    newContent.className = 'tab-content';
    newContent.id = 'content-' + tabId;

    const receiveArea = newContent.querySelector('.receive-area');
    if (receiveArea) {
        receiveArea.innerHTML = '';
        addDataLine(receiveArea, 'RX', initialMessage);
    }

    const duplicateReceiveId = newContent.querySelector('#receive-area');
    if (duplicateReceiveId) {
        duplicateReceiveId.removeAttribute('id');
    }

    if (tabsContainer && tabAdd) {
        tabsContainer.insertBefore(newTab, tabAdd);
    }
    if (editorArea) {
        editorArea.appendChild(newContent);
    }
    loadHistoryFromStorage(newContent.querySelector('.send-section'));

    return newTab;
}

function initializeBottomTabs() {
    const bottomTabs = document.querySelector('.bottom-tabs');
    const bottomContents = document.querySelectorAll('.bottom-panel-content');

    if (!bottomTabs) {
        return;
    }

    bottomTabs.addEventListener('click', function(event) {
        if (event.target.classList.contains('bottom-tab-close')) {
            const bottomPanel = document.querySelector('.bottom-panel');
            if (bottomPanel) {
                bottomPanel.style.display = 'none';
            }
            return;
        }

        const tab = event.target.closest('.bottom-tab');
        if (!tab) {
            return;
        }

        const panelId = tab.getAttribute('data-panel');
        document.querySelectorAll('.bottom-tab').forEach(t => t.classList.remove('active'));
        tab.classList.add('active');

        bottomContents.forEach(content => {
            content.classList.toggle('active', content.id === 'bottom-' + panelId);
        });
    });
}

function initializeTime() {
    updateTime();
    setInterval(updateTime, 1000);
}

function updateTime() {
    const now = new Date();
    const timeStr = now.getHours().toString().padStart(2, '0') + ':' +
                    now.getMinutes().toString().padStart(2, '0');
    const timeElement = document.getElementById('current-time');
    if (timeElement) {
        timeElement.textContent = timeStr;
    }
}

function initializeSendFunctionality() {
    document.addEventListener('click', function(event) {
        const button = event.target.closest('.send-actions .btn');
        if (!button) {
            return;
        }

        const sendSection = button.closest('.send-section');
        if (!sendSection) {
            return;
        }

        const label = button.textContent.trim();
        if (label === '发送') {
            sendFromSection(sendSection, { appendNewline: false });
        } else if (label === '发送新行') {
            sendFromSection(sendSection, { appendNewline: true });
        } else if (label === '循环发送' || label === '停止循环') {
            toggleLoopSend(sendSection, button);
        } else if (label === '清空') {
            const textarea = sendSection.querySelector('.send-textarea');
            if (textarea) {
                textarea.value = '';
            }
        } else if (label === '保存') {
            saveToHistory(sendSection);
        }
    });

    document.addEventListener('keydown', function(event) {
        const textarea = event.target.closest('.send-textarea');
        if (!textarea) {
            return;
        }

        if (event.ctrlKey && event.key === 'Enter') {
            event.preventDefault();
            const sendSection = textarea.closest('.send-section');
            if (sendSection) {
                sendFromSection(sendSection, { appendNewline: false });
            }
        }
    });
}

function sendFromSection(sendSection, options) {
    const config = options || {};
    const textarea = sendSection.querySelector('.send-textarea');
    if (!textarea) {
        return;
    }

    const rawValue = textarea.value;
    if (!rawValue.trim()) {
        return;
    }

    const payload = config.appendNewline ? rawValue + '\n' : rawValue;
    const receiveArea = getReceiveArea(sendSection);

    if (receiveArea) {
        addDataLine(receiveArea, 'TX', payload);
        if (!tauriInvoke) {
            setTimeout(() => {
                addDataLine(receiveArea, 'RX', 'Response: OK');
            }, 500);
        }
    }

    sendToBackend(payload, getSendEncoding(sendSection));

    if (!config.keepInput) {
        textarea.value = '';
    }
}

function toggleLoopSend(sendSection, button) {
    if (loopSendTimers.has(sendSection)) {
        clearInterval(loopSendTimers.get(sendSection));
        loopSendTimers.delete(sendSection);
        button.classList.remove('is-looping');
        button.textContent = '循环发送';
        return;
    }

    const textarea = sendSection.querySelector('.send-textarea');
    if (!textarea || !textarea.value.trim()) {
        return;
    }

    sendFromSection(sendSection, { appendNewline: false, keepInput: true });
    const timer = setInterval(() => {
        sendFromSection(sendSection, { appendNewline: false, keepInput: true });
    }, LOOP_INTERVAL_MS);

    loopSendTimers.set(sendSection, timer);
    button.classList.add('is-looping');
    button.textContent = '停止循环';
}

function initializeLifecycleCleanup() {
    window.addEventListener('beforeunload', function() {
        stopAllLoopTimers();
        closeAllOpenPorts();
    });
}

function findPortNameByTabId(tabId) {
    for (const portName of portHandles.keys()) {
        if (portName.toLowerCase() === tabId) {
            return portName;
        }
    }
    return null;
}

async function closePortForTab(tabId) {
    if (!tauriInvoke || !tabId) {
        return false;
    }

    const portName = findPortNameByTabId(tabId);
    if (!portName) {
        return false;
    }

    const handle = portHandles.get(portName) || portName;
    try {
        await invokeCommand('close_port', { handle });
    } catch (error) {
        console.warn('close_port on tab close failed', error);
    }
    portHandles.delete(portName);
    return true;
}

function closeAllOpenPorts() {
    if (!tauriInvoke || portHandles.size === 0) {
        return;
    }

    for (const [portName, handle] of portHandles.entries()) {
        invokeCommand('close_port', { handle: handle || portName }).catch(error => {
            console.warn('close_port on unload failed', error);
        });
    }
    portHandles.clear();
}

function stopAllLoopTimers() {
    for (const sendSection of Array.from(loopSendTimers.keys())) {
        stopLoopSend(sendSection);
    }
}

function stopLoopSend(sendSection) {
    if (!loopSendTimers.has(sendSection)) {
        return false;
    }

    clearInterval(loopSendTimers.get(sendSection));
    loopSendTimers.delete(sendSection);

    const loopButton = sendSection.querySelector('.send-actions .btn:nth-child(3)');
    if (loopButton) {
        loopButton.classList.remove('is-looping');
        loopButton.textContent = '循环发送';
    }
    return true;
}

function stopLoopTimersForTab(tabContent) {
    if (!tabContent) {
        return;
    }
    const sendSection = tabContent.querySelector('.send-section');
    if (sendSection) {
        stopLoopSend(sendSection);
    }
}

function getTabContentByPortName(portName) {
    if (!portName) {
        return null;
    }
    return document.getElementById('content-' + portName.toLowerCase());
}

function saveToHistory(sendSection) {
    const textarea = sendSection.querySelector('.send-textarea');
    const historyList = sendSection.querySelector('.history-list');
    if (!textarea || !historyList) {
        return;
    }

    const command = textarea.value.trim();
    if (!command) {
        return;
    }

    const existing = Array.from(historyList.querySelectorAll('.history-item'))
        .some(item => item.textContent === command);

    if (existing) {
        return;
    }

    const item = document.createElement('div');
    item.className = 'history-item';
    item.textContent = command;
    historyList.prepend(item);
    persistHistory(sendSection);
}

function initializeCommandHistory() {
    document.addEventListener('click', function(event) {
        const item = event.target.closest('.history-item');
        if (!item) {
            return;
        }

        const sendSection = item.closest('.send-section');
        if (!sendSection) {
            return;
        }

        const textarea = sendSection.querySelector('.send-textarea');
        if (textarea) {
            textarea.value = item.textContent;
            textarea.focus();
        }
    });
}

function initializeSerialList() {
    const serialList = document.querySelector('.serial-list');
    if (!serialList) {
        return;
    }

    serialList.addEventListener('click', function(event) {
        const item = event.target.closest('.serial-item');
        if (!item) {
            return;
        }

        selectSerialItem(item);

        const serialName = item.querySelector('.serial-name')?.textContent;
        const baudRate = item.querySelector('.serial-baud')?.textContent;
        if (!serialName || !baudRate) {
            return;
        }

        const tabId = serialName.toLowerCase();
        const existingTab = document.querySelector(`.tab[data-tab="${tabId}"]`);
        if (existingTab) {
            setActiveTab(tabId);
            return;
        }

        const newTab = createTab(tabId, `${serialName} - 串口通信`, `Connected at ${baudRate} baud`);
        setActiveTab(newTab.getAttribute('data-tab'));
    });

    const firstItem = serialList.querySelector('.serial-item');
    if (firstItem) {
        selectSerialItem(firstItem);
    }
}

function selectSerialItem(item) {
    document.querySelectorAll('.serial-item').forEach(i => i.classList.remove('selected'));
    item.classList.add('selected');
}

function initializeReceiveActions() {
    document.addEventListener('click', function(event) {
        const button = event.target.closest('.receive-section .btn-small');
        if (!button) {
            return;
        }

        const receiveSection = button.closest('.receive-section');
        const receiveArea = receiveSection?.querySelector('.receive-area');
        if (!receiveArea) {
            return;
        }

        const label = button.textContent.trim();
        if (label === '清空') {
            receiveArea.innerHTML = '';
        } else if (label === '导出') {
            exportReceiveArea(receiveArea);
        }
    });
}

function initializeReceiveFilters() {
    document.addEventListener('input', function(event) {
        const input = event.target.closest('.receive-section .search-input');
        if (!input) {
            return;
        }
        const section = input.closest('.receive-section');
        if (section) {
            applyReceiveFilter(section);
        }
    });

    document.addEventListener('change', function(event) {
        const select = event.target.closest('.receive-section .filter-select');
        if (!select) {
            return;
        }
        const section = select.closest('.receive-section');
        if (section) {
            applyReceiveFilter(section);
        }
    });
}

function applyReceiveFilter(section) {
    const query = section.querySelector('.search-input')?.value.trim().toLowerCase() ?? '';
    const filter = section.querySelector('.filter-select')?.value ?? '全部';

    section.querySelectorAll('.data-line').forEach(line => {
        const isRx = line.classList.contains('rx');
        const isTx = line.classList.contains('tx');
        const text = line.textContent.toLowerCase();

        const matchesFilter = filter === '全部' || (filter === 'RX' && isRx) || (filter === 'TX' && isTx);
        const matchesQuery = !query || text.includes(query);

        line.style.display = matchesFilter && matchesQuery ? '' : 'none';
    });
}

function initializeBottomLogActions() {
    document.addEventListener('input', function(event) {
        const input = event.target.closest('.log-header .search-input');
        if (!input) {
            return;
        }
        const container = input.closest('.log-content');
        if (container) {
            applyLogFilter(container);
        }
    });

    document.addEventListener('change', function(event) {
        const select = event.target.closest('.log-header .filter-select');
        if (!select) {
            return;
        }
        const container = select.closest('.log-content');
        if (container) {
            applyLogFilter(container);
        }
    });

    document.addEventListener('click', function(event) {
        const button = event.target.closest('.log-header .btn-small');
        if (!button) {
            return;
        }

        const label = button.textContent.trim();
        const container = button.closest('.log-content');
        const logBody = container?.querySelector('.log-body');
        if (!logBody) {
            return;
        }

        if (label === '清空') {
            logBody.innerHTML = '';
        } else if (label === '导出') {
            exportLogArea(logBody);
        }
    });
}

function applyLogFilter(container) {
    const query = container.querySelector('.search-input')?.value.trim().toLowerCase() ?? '';
    const filter = container.querySelector('.filter-select')?.value ?? '全部';

    container.querySelectorAll('.log-entry').forEach(entry => {
        const text = entry.textContent.toLowerCase();
        const levelMatch = filter === '全部' || text.includes(`[${filter.toLowerCase()}]`);
        const queryMatch = !query || text.includes(query);
        entry.style.display = levelMatch && queryMatch ? '' : 'none';
    });
}

function initializeConfigButtons() {
    const buttonGroup = document.querySelector('.panel-section .button-group');
    if (!buttonGroup) {
        return;
    }

    buttonGroup.addEventListener('click', async function(event) {
        const button = event.target.closest('.btn');
        if (!button) {
            return;
        }

        const selectedItem = document.querySelector('.serial-item.selected');
        if (!selectedItem) {
            return;
        }

        const buttons = Array.from(buttonGroup.querySelectorAll('.btn'));
        const actionIndex = buttons.indexOf(button);

        if (actionIndex === 0) {
            const connected = await openSelectedPort(selectedItem);
            if (connected) {
                setSerialConnected(selectedItem, true);
            }
        } else if (actionIndex === 1) {
            const disconnected = await closeSelectedPort(selectedItem);
            if (disconnected) {
                setSerialConnected(selectedItem, false);
                const portName = getSelectedPortName(selectedItem);
                stopLoopTimersForTab(getTabContentByPortName(portName));
            }
        } else if (actionIndex === 2) {
            const refreshed = await refreshSerialList();
            if (!refreshed) {
                highlightSerialList();
            }
        } else if (actionIndex === 3) {
            const saved = await savePortParams(selectedItem);
            if (saved) {
                flashSerialItem(selectedItem);
            }
        }
    });
}

function setSerialConnected(item, connected) {
    item.classList.toggle('connected', connected);
    const status = item.querySelector('.serial-status');
    if (status) {
        status.textContent = connected ? '● 已连接' : '○ 未连接';
        status.classList.toggle('connected', connected);
    }

    const serialName = item.querySelector('.serial-name')?.textContent ?? '';
    const baudRate = item.querySelector('.serial-baud')?.textContent ?? '';
    updateStatusBar(serialName, baudRate, connected);
}

function updateStatusBar(serialName, baudRate, connected) {
    const statusItem = document.querySelector('.status-left .status-item.connected');
    if (!statusItem) {
        return;
    }

    if (!serialName) {
        return;
    }

    statusItem.textContent = connected
        ? `● ${serialName} (${baudRate})`
        : `○ ${serialName} (${baudRate})`;
}

function highlightSerialList() {
    const list = document.querySelector('.serial-list');
    if (!list) {
        return;
    }

    list.classList.add('flash');
    setTimeout(() => list.classList.remove('flash'), 600);
}

function flashSerialItem(item) {
    item.classList.add('flash');
    setTimeout(() => item.classList.remove('flash'), 600);
}

function addDataLine(receiveArea, direction, data, timestamp) {
    const dataLine = document.createElement('div');
    dataLine.className = 'data-line ' + direction.toLowerCase();
    const ts = timestamp ?? getCurrentTimestamp();
    dataLine.innerHTML = `
        <span class="timestamp">[${ts}]</span>
        <span class="direction">${direction}:</span>
        <span class="data">${escapeHtml(data)}</span>
    `;
    receiveArea.appendChild(dataLine);

    trimReceiveArea(receiveArea);

    const section = receiveArea.closest('.receive-section');
    if (section) {
        applyReceiveFilter(section);
    }

    receiveArea.scrollTop = receiveArea.scrollHeight;
}

function trimReceiveArea(receiveArea) {
    const lines = receiveArea.querySelectorAll('.data-line');
    if (lines.length <= MAX_BUFFER_LINES) {
        return;
    }

    const extra = lines.length - MAX_BUFFER_LINES;
    for (let i = 0; i < extra; i += 1) {
        lines[i].remove();
    }

    const current = parseInt(receiveArea.dataset.trimmedCount ?? '0', 10);
    const trimmedCount = Number.isNaN(current) ? extra : current + extra;
    receiveArea.dataset.trimmedCount = trimmedCount.toString();
    const section = receiveArea.closest('.receive-section');
    updateTrimIndicator(section, trimmedCount);
}

function getCurrentTimestamp() {
    const now = new Date();
    return now.getHours().toString().padStart(2, '0') + ':' +
           now.getMinutes().toString().padStart(2, '0') + ':' +
           now.getSeconds().toString().padStart(2, '0') + '.' +
           now.getMilliseconds().toString().padStart(3, '0');
}

function getReceiveArea(sendSection) {
    const tabContent = sendSection.closest('.tab-content');
    return tabContent ? tabContent.querySelector('.receive-area') : null;
}

function exportReceiveArea(receiveArea) {
    const lines = Array.from(receiveArea.querySelectorAll('.data-line')).map(line => {
        const ts = line.querySelector('.timestamp')?.textContent ?? '';
        const dir = line.querySelector('.direction')?.textContent ?? '';
        const data = line.querySelector('.data')?.textContent ?? '';
        return `${ts} ${dir} ${data}`.trim();
    });

    exportTextToFile(lines.join('\n'), `serial-log-${Date.now()}.txt`);
}

function exportLogArea(logBody) {
    const lines = Array.from(logBody.querySelectorAll('.log-entry')).map(entry => entry.textContent);
    exportTextToFile(lines.join('\n'), `app-log-${Date.now()}.txt`);
}

function downloadText(content, filename) {
    const blob = new Blob([content], { type: 'text/plain;charset=utf-8' });
    const url = URL.createObjectURL(blob);

    const link = document.createElement('a');
    link.href = url;
    link.download = filename;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);

    URL.revokeObjectURL(url);
}

function escapeHtml(value) {
    const div = document.createElement('div');
    div.textContent = value;
    return div.innerHTML;
}

function startSimulatedData() {
    const messages = [
        'Temperature: 25.5°C',
        'Humidity: 60%',
        'Voltage: 3.3V',
        'Current: 120mA',
        'Status: OK',
        '0x01 0x02 0x03 0x04 0x05'
    ];

    setInterval(() => {
        const receiveArea = document.querySelector('.tab-content.active .receive-area');
        if (!receiveArea) {
            return;
        }

        const randomMessage = messages[Math.floor(Math.random() * messages.length)];
        addDataLine(receiveArea, 'RX', randomMessage);
    }, 3000);
}

function refreshSerialList() {
    if (!tauriInvoke) {
        return Promise.resolve(false);
    }

    return invokeCommand('list_ports')
        .then(ports => {
            if (!Array.isArray(ports)) {
                return false;
            }

            const list = document.querySelector('.serial-list');
            if (!list) {
                return false;
            }

            const baudRate = document.querySelector('.config-grid .config-select')?.value ?? '115200';
            list.innerHTML = '';

            ports.forEach(port => {
                const item = document.createElement('div');
                item.className = "serial-item";
                const details = formatPortDetails(port);
                item.innerHTML = `
                    <div class="serial-info">
                        <span class="serial-name">${port.name}</span>
                        <span class="serial-baud">${baudRate}</span>
                    </div>
                    <span class="serial-status">? ???</span>
                    <div class="serial-details">
                        <span>${details}</span>
                    </div>
                `;
                list.appendChild(item);
            });

            const firstItem = list.querySelector('.serial-item');
            if (firstItem) {
                selectSerialItem(firstItem);
            }

            return true;
        })
        .catch(error => {
            console.warn('list_ports failed', error);
            return false;
        });
}

function formatPortDetails(port) {
    const parts = [];
    if (port?.description) {
        parts.push(port.description);
    }
    if (port?.vid != null && port?.pid != null) {
        const vid = port.vid.toString(16).padStart(4, "0");
        const pid = port.pid.toString(16).padStart(4, "0");
        parts.push(`VID:PID ${vid}:${pid}`);
    }
    return parts.length ? parts.join(" | ") : "????";
}

function getSendEncoding(sendSection) {
    const mode = sendSection?.querySelector('.mode-select')?.value ?? 'ASCII';
    if (mode === 'HEX') {
        return 'hex';
    }
    return 'ascii';
}

function formatTimestampMs(timestampMs) {
    if (!timestampMs) {
        return null;
    }
    const date = new Date(timestampMs);
    const hours = date.getHours().toString().padStart(2, '0');
    const minutes = date.getMinutes().toString().padStart(2, '0');
    const seconds = date.getSeconds().toString().padStart(2, '0');
    const millis = date.getMilliseconds().toString().padStart(3, '0');
    return `${hours}:${minutes}:${seconds}.${millis}`;
}

async function savePortParams(selectedItem) {
    const port = getSelectedPortName(selectedItem);
    if (!port || !tauriInvoke) {
        return false;
    }

    const handle = portHandles.get(port) || port;
    try {
        await invokeCommand('set_port_params', { handle, params: getPortParams() });
        return true;
    } catch (error) {
        console.warn('set_port_params failed', error);
    }

    return false;
}

function formatReceivedPayload(payload) {
    const tabContent = getTabContentByPortName(payload?.port);
    const mode = tabContent?.querySelector('.mode-select')?.value
        ?? document.querySelector('.tab-content.active .mode-select')?.value
        ?? 'HEX';
    if (mode === 'HEX') {
        return payload?.data_hex ?? '';
    }
    return payload?.data_ascii ?? payload?.data_hex ?? '';
}

function getHistoryStorageKey(sendSection) {
    const tabContent = sendSection?.closest('.tab-content');
    const tabId = tabContent?.id ?? 'default';
    return `${HISTORY_STORAGE_PREFIX}${tabId}`;
}

function loadHistoryFromStorage(sendSection) {
    if (!sendSection || !window.localStorage) {
        return;
    }

    const key = getHistoryStorageKey(sendSection);
    const stored = window.localStorage.getItem(key);
    if (!stored) {
        return;
    }

    let items;
    try {
        items = JSON.parse(stored);
    } catch (error) {
        return;
    }

    if (!Array.isArray(items)) {
        return;
    }

    const historyList = sendSection.querySelector('.history-list');
    if (!historyList) {
        return;
    }

    historyList.innerHTML = '';
    items.forEach(command => {
        const item = document.createElement('div');
        item.className = 'history-item';
        item.textContent = command;
        historyList.appendChild(item);
    });
}

function persistHistory(sendSection) {
    if (!sendSection || !window.localStorage) {
        return;
    }

    const historyList = sendSection.querySelector('.history-list');
    if (!historyList) {
        return;
    }

    const items = Array.from(historyList.querySelectorAll('.history-item'))
        .map(item => item.textContent)
        .filter(Boolean);
    window.localStorage.setItem(getHistoryStorageKey(sendSection), JSON.stringify(items));
}

function exportTextToFile(content, filename) {
    if (tauriInvoke) {
        return invokeCommand('export_log', { content, filename })
            .then(response => {
                if (response?.path) {
                    console.info('log saved to', response.path);
                }
                return true;
            })
            .catch(error => {
                console.warn('export_log failed', error);
                downloadText(content, filename);
                return false;
            });
    }

    downloadText(content, filename);
    return Promise.resolve(true);
}

function updateTrimIndicator(section, count) {
    if (!section) {
        return;
    }
    const header = section.querySelector('.section-header');
    if (!header) {
        return;
    }
    let indicator = header.querySelector('.trim-indicator');
    if (!indicator) {
        indicator = document.createElement('span');
        indicator.className = 'trim-indicator';
        indicator.style.marginLeft = '8px';
        indicator.style.fontSize = '11px';
        indicator.style.color = '#A80000';
        header.appendChild(indicator);
    }
    indicator.textContent = `??: ${count}`;
}

function initializeCommandList() {
    document.addEventListener('click', function(event) {
        const item = event.target.closest('.command-item');
        if (!item) {
            return;
        }

        const sendSection = document.querySelector('.tab-content.active .send-section');
        if (!sendSection) {
            return;
        }

        const textarea = sendSection.querySelector('.send-textarea');
        if (!textarea) {
            return;
        }

        textarea.value = item.textContent.replace(/^[•·\-*]?\s*/, '');
        textarea.focus();
    });
}
