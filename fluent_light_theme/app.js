document.addEventListener('DOMContentLoaded', function() {
    initializeActivityBar();
    initializeTabs();
    initializeBottomTabs();
    initializeTime();
    initializeSendFunctionality();
    initializeCommandHistory();
    initializeSerialList();
});

// 活动栏切换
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

// 标签页切换
function initializeTabs() {
    const tabs = document.querySelectorAll('.tab');
    const tabContents = document.querySelectorAll('.tab-content');

    tabs.forEach(tab => {
        tab.addEventListener('click', function(e) {
            if (e.target.classList.contains('tab-close')) {
                return;
            }

            const tabId = this.getAttribute('data-tab');

            tabs.forEach(t => t.classList.remove('active'));
            this.classList.add('active');

            tabContents.forEach(content => {
                content.classList.remove('active');
                if (content.id === 'content-' + tabId) {
                    content.classList.add('active');
                }
            });
        });
    });

    // 关闭标签页
    document.querySelectorAll('.tab-close').forEach(closeBtn => {
        closeBtn.addEventListener('click', function(e) {
            e.stopPropagation();
            const tab = this.closest('.tab');
            const tabId = tab.getAttribute('data-tab');

            if (tab.classList.contains('active')) {
                const otherTabs = document.querySelectorAll('.tab:not([data-tab="' + tabId + '"])');
                if (otherTabs.length > 0) {
                    otherTabs[0].click();
                }
            }

            tab.remove();
            const content = document.getElementById('content-' + tabId);
            if (content) {
                content.remove();
            }
        });
    });

    // 添加新标签页
    document.querySelector('.tab-add').addEventListener('click', function() {
        const newTabId = 'com' + (document.querySelectorAll('.tab').length + 1);
        const newTab = document.createElement('div');
        newTab.className = 'tab';
        newTab.setAttribute('data-tab', newTabId);
        newTab.innerHTML = `
            <span class="tab-title">COM${document.querySelectorAll('.tab').length + 1} - 串口通信</span>
            <span class="tab-close">×</span>
        `;

        const newContent = document.createElement('div');
        newContent.className = 'tab-content';
        newContent.id = 'content-' + newTabId;
        newContent.innerHTML = `
            <div class="receive-section">
                <div class="section-header">
                    <span class="section-title">📥 数据接收区</span>
                    <div class="section-actions">
                        <input type="text" class="search-input" placeholder="🔍 搜索...">
                        <select class="filter-select">
                            <option>全部</option>
                            <option>RX</option>
                            <option>TX</option>
                        </select>
                        <button class="btn-small">清空</button>
                        <button class="btn-small">导出</button>
                    </div>
                </div>
                <div class="receive-area">
                    <div class="data-line rx">
                        <span class="timestamp">[${getCurrentTimestamp()}]</span>
                        <span class="direction">RX:</span>
                        <span class="data">Waiting for connection...</span>
                    </div>
                </div>
            </div>

            <div class="send-section">
                <div class="section-header">
                    <span class="section-title">📤 数据发送区</span>
                    <div class="send-mode">
                        <select class="mode-select">
                            <option>HEX</option>
                            <option>ASCII</option>
                            <option>混合</option>
                        </select>
                    </div>
                </div>
                <div class="send-input-area">
                    <textarea class="send-textarea" placeholder="输入命令或数据..."></textarea>
                </div>
                <div class="send-actions">
                    <button class="btn btn-primary">发送</button>
                    <button class="btn btn-secondary">发送新行</button>
                    <button class="btn btn-secondary">循环发送</button>
                    <button class="btn btn-secondary">清空</button>
                    <button class="btn btn-secondary">保存</button>
                </div>

                <div class="command-history">
                    <div class="history-title">📜 命令历史（点击快速发送）</div>
                    <div class="history-list">
                        <div class="history-item">device_info</div>
                        <div class="history-item">get_status</div>
                        <div class="history-item">reset_device</div>
                    </div>
                </div>
            </div>
        `;

        document.querySelector('.tabs').insertBefore(newTab, document.querySelector('.tab-add'));
        document.querySelector('.editor-area').appendChild(newContent);

        newTab.click();
    });
}

// 底部标签页切换
function initializeBottomTabs() {
    const bottomTabs = document.querySelectorAll('.bottom-tab');
    const bottomContents = document.querySelectorAll('.bottom-panel-content');

    bottomTabs.forEach(tab => {
        tab.addEventListener('click', function() {
            if (this.classList.contains('bottom-tab-close')) {
                return;
            }

            const panelId = this.getAttribute('data-panel');

            bottomTabs.forEach(t => t.classList.remove('active'));
            this.classList.add('active');

            bottomContents.forEach(content => {
                content.classList.remove('active');
                if (content.id === 'bottom-' + panelId) {
                    content.classList.add('active');
                }
            });
        });
    });

    // 关闭底部面板
    document.querySelector('.bottom-tab-close').addEventListener('click', function() {
        const bottomPanel = document.querySelector('.bottom-panel');
        bottomPanel.style.display = 'none';
    });
}

// 时间更新
function initializeTime() {
    updateTime();
    setInterval(updateTime, 1000);
}

function updateTime() {
    const now = new Date();
    const timeStr = now.getHours().toString().padStart(2, '0') + ':' +
                    now.getMinutes().toString().padStart(2, '0');
    document.getElementById('current-time').textContent = timeStr;
}

// 发送功能
function initializeSendFunctionality() {
    document.querySelectorAll('.send-actions .btn-primary').forEach(btn => {
        btn.addEventListener('click', function() {
            const sendSection = this.closest('.send-section');
            const textarea = sendSection.querySelector('.send-textarea');
            const data = textarea.value.trim();

            if (data) {
                const receiveArea = sendSection.closest('.tab-content').querySelector('.receive-area');
                addDataLine(receiveArea, 'TX', data);
                textarea.value = '';

                setTimeout(() => {
                    addDataLine(receiveArea, 'RX', 'Response: OK');
                }, 500);
            }
        });
    });

    document.querySelectorAll('.send-actions .btn-secondary').forEach(btn => {
        if (btn.textContent === '清空') {
            btn.addEventListener('click', function() {
                const sendSection = this.closest('.send-section');
                const textarea = sendSection.querySelector('.send-textarea');
                textarea.value = '';
            });
        }
    });
}

// 添加数据行
function addDataLine(receiveArea, direction, data) {
    const dataLine = document.createElement('div');
    dataLine.className = 'data-line ' + direction.toLowerCase();
    dataLine.innerHTML = `
        <span class="timestamp">[${getCurrentTimestamp()}]</span>
        <span class="direction">${direction}:</span>
        <span class="data">${data}</span>
    `;
    receiveArea.appendChild(dataLine);
    receiveArea.scrollTop = receiveArea.scrollHeight;
}

// 获取当前时间戳
function getCurrentTimestamp() {
    const now = new Date();
    return now.getHours().toString().padStart(2, '0') + ':' +
           now.getMinutes().toString().padStart(2, '0') + ':' +
           now.getSeconds().toString().padStart(2, '0') + '.' +
           now.getMilliseconds().toString().padStart(3, '0');
}

// 命令历史
function initializeCommandHistory() {
    document.querySelectorAll('.history-item').forEach(item => {
        item.addEventListener('click', function() {
            const command = this.textContent;
            const sendSection = this.closest('.send-section');
            const textarea = sendSection.querySelector('.send-textarea');
            textarea.value = command;
        });
    });
}

// 串口列表点击
function initializeSerialList() {
    document.querySelectorAll('.serial-item').forEach(item => {
        item.addEventListener('click', function() {
            const serialName = this.querySelector('.serial-name').textContent;
            const baudRate = this.querySelector('.serial-baud').textContent;

            const existingTab = document.querySelector(`.tab[data-tab="${serialName.toLowerCase()}"]`);
            if (existingTab) {
                existingTab.click();
            } else {
                const newTab = document.createElement('div');
                newTab.className = 'tab';
                newTab.setAttribute('data-tab', serialName.toLowerCase());
                newTab.innerHTML = `
                    <span class="tab-title">${serialName} - 串口通信</span>
                    <span class="tab-close">×</span>
                `;

                const newContent = document.createElement('div');
                newContent.className = 'tab-content';
                newContent.id = 'content-' + serialName.toLowerCase();
                newContent.innerHTML = `
                    <div class="receive-section">
                        <div class="section-header">
                            <span class="section-title">📥 数据接收区</span>
                            <div class="section-actions">
                                <input type="text" class="search-input" placeholder="🔍 搜索...">
                                <select class="filter-select">
                                    <option>全部</option>
                                    <option>RX</option>
                                    <option>TX</option>
                                </select>
                                <button class="btn-small">清空</button>
                                <button class="btn-small">导出</button>
                            </div>
                        </div>
                        <div class="receive-area">
                            <div class="data-line rx">
                                <span class="timestamp">[${getCurrentTimestamp()}]</span>
                                <span class="direction">RX:</span>
                                <span class="data">Connected at ${baudRate} baud</span>
                            </div>
                        </div>
                    </div>

                    <div class="send-section">
                        <div class="section-header">
                            <span class="section-title">📤 数据发送区</span>
                            <div class="send-mode">
                                <select class="mode-select">
                                    <option>HEX</option>
                                    <option>ASCII</option>
                                    <option>混合</option>
                                </select>
                            </div>
                        </div>
                        <div class="send-input-area">
                            <textarea class="send-textarea" placeholder="输入命令或数据..."></textarea>
                        </div>
                        <div class="send-actions">
                            <button class="btn btn-primary">发送</button>
                            <button class="btn btn-secondary">发送新行</button>
                            <button class="btn btn-secondary">循环发送</button>
                            <button class="btn btn-secondary">清空</button>
                            <button class="btn btn-secondary">保存</button>
                        </div>

                        <div class="command-history">
                            <div class="history-title">📜 命令历史（点击快速发送）</div>
                            <div class="history-list">
                                <div class="history-item">device_info</div>
                                <div class="history-item">get_status</div>
                                <div class="history-item">reset_device</div>
                            </div>
                        </div>
                    </div>
                `;

                document.querySelector('.tabs').insertBefore(newTab, document.querySelector('.tab-add'));
                document.querySelector('.editor-area').appendChild(newContent);

                newTab.click();
            }
        });
    });
}

// 模拟实时数据接收
function simulateDataReceiving() {
    const receiveAreas = document.querySelectorAll('.receive-area.active');
    receiveAreas.forEach(area => {
        const messages = [
            'Temperature: 25.5°C',
            'Humidity: 60%',
            'Voltage: 3.3V',
            'Current: 120mA',
            'Status: OK',
            '0x01 0x02 0x03 0x04 0x05'
        ];

        setInterval(() => {
            const randomMessage = messages[Math.floor(Math.random() * messages.length)];
            addDataLine(area, 'RX', randomMessage);
        }, 3000);
    });
}

// 启动模拟数据接收
setTimeout(simulateDataReceiving, 2000);