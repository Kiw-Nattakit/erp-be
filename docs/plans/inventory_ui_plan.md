# 📦 ข้อกำหนดออกแบบ UI สำหรับระบบ Inventory Management

**เวอร์ชัน:** 1.0  
**วันที่:** 2024  
**Tech Stack:** React + Vite + TypeScript + Ant Design + lucide-react

---

## 1. โครงสร้างไฟล์ (File Structure)

### 1.1 ไฟล์ที่ต้องสร้างใหม่ (CREATE)

```
src/components/Inventory/
├── hooks/
│   └── useInventoryDrawer.ts          # [NEW] Custom hook สำหรับจัดการ Drawer state
├── forms/
│   ├── AdjustStockForm.tsx           # [NEW] ฟอร์มปรับปรุงยอดสต็อก
│   ├── CreatePRForm.tsx              # [NEW] ฟอร์มสร้างใบขอซื้อ (PR)
│   ├── CreatePOForm.tsx              # [NEW] ฟอร์มสร้างใบสั่งซื้อ (PO)
│   ├── GoodsReceiptForm.tsx          # [NEW] ฟอร์มรับสินค้า (GR)
│   └── TransferStockForm.tsx         # [NEW] ฟอร์มโอนสินค้าระหว่างคลัง
├── drawers/
│   ├── AdjustStockDrawer.tsx         # [NEW] Drawer ปรับปรุงยอด
│   ├── CreatePRDrawer.tsx            # [NEW] Drawer สร้าง PR
│   ├── CreatePODrawer.tsx            # [NEW] Drawer สร้าง PO
│   ├── GoodsReceiptDrawer.tsx        # [NEW] Drawer รับสินค้า
│   └── TransferStockDrawer.tsx      # [NEW] Drawer โอนสินค้า
└── components/
    ├── InventoryFilters.tsx          # [NEW] Component ค้นหาและกรอง
    └── InventoryTable.tsx            # [NEW] Component Table หลัก
```

### 1.2 ไฟล์ที่ต้องแก้ไข (MODIFY)

```
src/components/Inventory/
├── Inventory.tsx                     # [MODIFY] เพิ่ม Drawer providers
├── InventoryBalance/InventoryBalance.tsx  # [MODIFY] รวม Drawer ใหม่
├── List/InventoryList.tsx           # [MODIFY] ใช้ Table component ใหม่
├── Inbound/Inbound.tsx              # [MODIFY] เปลี่ยนเป็น Drawer แทน Tab
└── Outbound/Outbound.tsx            # [MODIFY] เปลี่ยนเป็น Drawer แทน Tab
```

### 1.3 ไฟล์ที่ควรลบ (DELETE)

```
src/components/Inventory/
├── Form/InventoryForm.tsx           # [DELETE] แทนที่ด้วย Form ใหม่ใน drawers/
└── Form/InventoryForm.css           # [DELETE] CSS ที่ไม่ใช้แล้ว
```

---

## 2. Dependencies

### 2.1 ไม่ต้องติดตั้งเพิ่ม (ใช้ที่มีอยู่)

- `antd` (Ant Design) - Drawer, Modal, Table, Form, Select, Input, DatePicker
- `lucide-react` - Icons
- `@ant-design/icons` - Additional icons

### 2.2 การใช้งานจาก Existing Code

```typescript
// Import ที่มีอยู่แล้ว
import { useInventory } from '../../../hooks/useInventory';
import { inventoryService, type AdjustStockRequest, type TransferStockRequest } from '../api/inventoryService';
import { WarehouseSelect } from '../shared/WarehouseSelect/WarehouseSelect';
```

---

## 3. การจัดการ State (State Management Design)

### 3.1 Pattern: Centralized Drawer State Hook

ใช้ **Custom Hook** เดียวสำหรับควบคุม Drawer ทั้งหมด เพื่อให้โค้ดสะอาดและง่ายต่อการ maintain

```typescript
// src/components/Inventory/hooks/useInventoryDrawer.ts

import { useState, useCallback } from 'react';

// ประเภทของ Drawer
export type DrawerType = 
  | 'adjust'        // ปรับปรุงยอดสต็อก
  | 'createPR'       // สร้างใบขอซื้อ
  | 'createPO'       // สร้างใบสั่งซื้อ
  | 'goodsReceipt'   // รับสินค้า
  | 'transfer';      // โอนสินค้า

// ข้อมูลเริ่มต้นสำหรับแต่ละ Drawer
export interface DrawerData {
  adjust?: {
    sku_id?: string;
    warehouse_id?: string;
  };
  transfer?: {
    from_warehouse_id?: string;
  };
  goodsReceipt?: {
    po_id?: string;
  };
}

export function useInventoryDrawer() {
  // State หลัก
  const [activeDrawer, setActiveDrawer] = useState<DrawerType | null>(null);
  const [drawerData, setDrawerData] = useState<DrawerData>({});
  const [drawerKey, setDrawerKey] = useState(0); // ใช้สำหรับ force re-render

  // Actions
  const openDrawer = useCallback((type: DrawerType, data?: DrawerData) => {
    setActiveDrawer(type);
    setDrawerData(data || {});
    setDrawerKey(prev => prev + 1);
  }, []);

  const closeDrawer = useCallback(() => {
    setActiveDrawer(null);
    setDrawerData({});
  }, []);

  const isDrawerOpen = useCallback((type: DrawerType) => {
    return activeDrawer === type;
  }, [activeDrawer]);

  return {
    // State
    activeDrawer,
    drawerData,
    drawerKey,
    
    // Actions
    openDrawer,
    closeDrawer,
    isDrawerOpen,
    
    // Convenience checks
    isAdjustOpen: activeDrawer === 'adjust',
    isCreatePROpen: activeDrawer === 'createPR',
    isCreatePOOpen: activeDrawer === 'createPO',
    isGoodsReceiptOpen: activeDrawer === 'goodsReceipt',
    isTransferOpen: activeDrawer === 'transfer',
  };
}
```

### 3.2 การใช้งานใน Component หลัก

```typescript
// src/components/Inventory/InventoryBalance/InventoryBalance.tsx (ตัวอย่าง)

import { useInventoryDrawer } from '../../hooks/useInventoryDrawer';
import { AdjustStockDrawer } from '../../drawers/AdjustStockDrawer';
import { TransferStockDrawer } from '../../drawers/TransferStockDrawer';
import { Button } from 'antd';
import { Plus, ArrowRightLeft } from 'lucide-react';

export function InventoryBalance() {
  const {
    openDrawer,
    closeDrawer,
    isAdjustOpen,
    isTransferOpen,
    drawerData,
    drawerKey,
  } = useInventoryDrawer();

  return (
    <div>
      {/* Action Buttons */}
      <Button 
        icon={<Plus />}
        onClick={() => openDrawer('adjust')}
      >
        ปรับปรุงยอด
      </Button>
      
      <Button 
        icon={<ArrowRightLeft />}
        onClick={() => openDrawer('transfer')}
      >
        โอนสินค้า
      </Button>

      {/* Drawers */}
      <AdjustStockDrawer
        key={drawerKey}
        open={isAdjustOpen}
        onClose={closeDrawer}
        initialData={drawerData.adjust}
      />
      
      <TransferStockDrawer
        key={`transfer-${drawerKey}`}
        open={isTransferOpen}
        onClose={closeDrawer}
        initialData={drawerData.transfer}
      />
    </div>
  );
}
```

---

## 4. Component Specifications

### 4.1 Drawer Components

#### 4.1.1 AdjustStockDrawer

```typescript
// src/components/Inventory/drawers/AdjustStockDrawer.tsx

interface Props {
  open: boolean;
  onClose: () => void;
  initialData?: {
    sku_id?: string;
    warehouse_id?: string;
  };
  onSuccess?: () => void; // callback เมื่อสำเร็จ
}

import { Drawer, Form, Input, InputNumber, Select, Button, Space, message } from 'antd';
import { useInventory } from '../../hooks/useInventory';

export function AdjustStockDrawer({ open, onClose, initialData, onSuccess }: Props) {
  const [form] = Form.useForm();
  const { adjustStock, loading } = useInventory();

  const handleSubmit = async (values: {
    sku_id: string;
    warehouse_id: string;
    quantity: number;
    reason: string;
    notes?: string;
  }) => {
    try {
      await adjustStock(values);
      message.success('ปรับปรุงยอดสำเร็จ');
      form.resetFields();
      onClose();
      onSuccess?.();
    } catch {
      message.error('เกิดข้อผิดพลาด');
    }
  };

  return (
    <Drawer
      title="ปรับปรุงยอดสต็อก"
      placement="right"
      width={500}
      open={open}
      onClose={onClose}
      destroyOnClose
    >
      <Form
        form={form}
        layout="vertical"
        onFinish={handleSubmit}
        initialValues={initialData}
      >
        <Form.Item name="sku_id" label="SKU" rules={[{ required: true }]}>
          <Select showSearch placeholder="เลือก SKU" />
        </Form.Item>
        
        <Form.Item name="warehouse_id" label="คลังสินค้า" rules={[{ required: true }]}>
          <Select placeholder="เลือกคลังสินค้า" />
        </Form.Item>
        
        <Form.Item name="quantity" label="จำนวน" rules={[{ required: true }]}>
          <InputNumber style={{ width: '100%' }} />
        </Form.Item>
        
        <Form.Item name="reason" label="เหตุผล" rules={[{ required: true }]}>
          <Select options={[
            { value: 'cycle_count', label: 'ตรวจนับสต็อก' },
            { value: 'damage', label: 'สินค้าเสียหาย' },
            { value: 'return', label: 'รับคืน' },
            { value: 'other', label: 'อื่นๆ' },
          ]} />
        </Form.Item>
        
        <Form.Item name="notes" label="หมายเหตุ">
          <Input.TextArea rows={3} />
        </Form.Item>

        <Space style={{ width: '100%', justifyContent: 'flex-end' }}>
          <Button onClick={onClose}>ยกเลิก</Button>
          <Button type="primary" htmlType="submit" loading={loading}>
            บันทึก
          </Button>
        </Space>
      </Form>
    </Drawer>
  );
}
```

#### 4.1.2 TransferStockDrawer

```typescript
// src/components/Inventory/drawers/TransferStockDrawer.tsx

import { Drawer, Form, Select, InputNumber, Table, Button, Space, Card, message } from 'antd';
import { ArrowRight } from 'lucide-react';

interface TransferItem {
  sku_id: string;
  sku_code: string;
  sku_name: string;
  quantity: number;
}

interface Props {
  open: boolean;
  onClose: () => void;
  initialData?: { from_warehouse_id?: string };
  onSuccess?: () => void;
}

export function TransferStockDrawer({ open, onClose, initialData, onSuccess }: Props) {
  const [form] = Form.useForm();
  const [items, setItems] = useState<TransferItem[]>([]);
  const [loading, setLoading] = useState(false);

  const handleSubmit = async () => {
    const values = await form.validateFields();
    setLoading(true);
    try {
      // Call transfer API
      message.success('โอนสินค้าสำเร็จ');
      form.resetFields();
      setItems([]);
      onClose();
      onSuccess?.();
    } catch {
      message.error('เกิดข้อผิดพลาด');
    } finally {
      setLoading(false);
    }
  };

  return (
    <Drawer
      title="โอนสินค้าระหว่างคลัง"
      placement="right"
      width={600}
      open={open}
      onClose={onClose}
      destroyOnClose
    >
      <Space direction="vertical" style={{ width: '100%' }} size="large">
        <Card size="small">
          <Space>
            <Form.Item name="from_warehouse_id" label="จากคลัง" style={{ marginBottom: 0 }}>
              <Select style={{ width: 200 }} />
            </Form.Item>
            <ArrowRight size={20} />
            <Form.Item name="to_warehouse_id" label="ไปยังคลัง" style={{ marginBottom: 0 }}>
              <Select style={{ width: 200 }} />
            </Form.Item>
          </Space>
        </Card>

        {/* Item List Table */}
        <Table
          dataSource={items}
          columns={[
            { title: 'SKU', dataIndex: 'sku_code' },
            { title: 'ชื่อสินค้า', dataIndex: 'sku_name' },
            { title: 'จำนวน', dataIndex: 'quantity' },
          ]}
          pagination={false}
          size="small"
        />

        <Form.Item name="notes" label="หมายเหตุ">
          <Input.TextArea rows={2} />
        </Form.Item>

        <Space style={{ width: '100%', justifyContent: 'flex-end' }}>
          <Button onClick={onClose}>ยกเลิก</Button>
          <Button type="primary" onClick={handleSubmit} loading={loading}>
            โอนสินค้า
          </Button>
        </Space>
      </Space>
    </Drawer>
  );
}
```

#### 4.1.3 CreatePRDrawer

```typescript
// src/components/Inventory/drawers/CreatePRDrawer.tsx

import { Drawer, Form, Table, InputNumber, Select, Button, Space, Card, message } from 'antd';
import { Plus, Trash2 } from 'lucide-react';

interface PRLineItem {
  key: string;
  sku_id: string;
  sku_code: string;
  sku_name: string;
  quantity: number;
  unit: string;
}

export function CreatePRDrawer({ open, onClose, onSuccess }: Props) {
  const [form] = Form.useForm();
  const [lineItems, setLineItems] = useState<PRLineItem[]>([]);

  const addLineItem = () => {
    setLineItems([
      ...lineItems,
      { key: Date.now().toString(), sku_id: '', sku_code: '', sku_name: '', quantity: 1, unit: 'ชิ้น' }
    ]);
  };

  const removeLineItem = (key: string) => {
    setLineItems(lineItems.filter(item => item.key !== key));
  };

  const handleSubmit = async () => {
    const values = await form.validateFields();
    // Call PR API
    message.success('สร้างใบขอซื้อสำเร็จ');
    onClose();
    onSuccess?.();
  };

  return (
    <Drawer
      title="สร้างใบขอซื้อ (PR)"
      placement="right"
      width={700}
      open={open}
      onClose={onClose}
      destroyOnClose
    >
      <Form form={form} layout="vertical">
        <Card size="small" title="ข้อมูลใบขอซื้อ">
          <Space>
            <Form.Item name="department" label="แผนก" style={{ marginBottom: 0 }}>
              <Select style={{ width: 150 }} />
            </Form.Item>
            <Form.Item name="priority" label="ความเร่งด่วน" style={{ marginBottom: 0 }}>
              <Select style={{ width: 120 }} options={[
                { value: 'normal', label: 'ปกติ' },
                { value: 'urgent', label: 'เร่งด่วน' },
              ]} />
            </Form.Item>
            <Form.Item name="required_date" label="วันที่ต้องการ" style={{ marginBottom: 0 }}>
              <DatePicker />
            </Form.Item>
          </Space>
        </Card>

        <Card size="small" title="รายการสินค้า" extra={
          <Button type="link" icon={<Plus />} onClick={addLineItem}>
            เพิ่มรายการ
          </Button>
        }>
          <Table
            dataSource={lineItems}
            columns={[
              { title: 'SKU', dataIndex: 'sku_code', width: 120 },
              { title: 'ชื่อสินค้า', dataIndex: 'sku_name' },
              { title: 'จำนวน', dataIndex: 'quantity', width: 100 },
              { title: 'หน่วย', dataIndex: 'unit', width: 80 },
              {
                title: '',
                width: 50,
                render: (_, record) => (
                  <Button type="link" danger icon={<Trash2 />} onClick={() => removeLineItem(record.key)} />
                )
              }
            ]}
            pagination={false}
            size="small"
          />
        </Card>

        <Form.Item name="remark" label="หมายเหตุ">
          <Input.TextArea rows={2} />
        </Form.Item>
      </Form>

      <Space style={{ width: '100%', justifyContent: 'flex-end', marginTop: 16 }}>
        <Button onClick={onClose}>ยกเลิก</Button>
        <Button type="primary" onClick={handleSubmit}>
          สร้างใบขอซื้อ
        </Button>
      </Space>
    </Drawer>
  );
}
```

#### 4.1.4 CreatePODrawer

คล้ายกับ CreatePRDrawer แต่เพิ่มฟิลด์:
- `supplier_id` - ซัพพลายเออร์
- `payment_terms` - เงื่อนไขการชำระเงิน
- `delivery_date` - วันที่ส่งมอบ

#### 4.1.5 GoodsReceiptDrawer

```typescript
// src/components/Inventory/drawers/GoodsReceiptDrawer.tsx

import { Drawer, Form, Select, Table, InputNumber, DatePicker, Button, Space, Card, message } from 'antd';

export function GoodsReceiptDrawer({ open, onClose, initialData, onSuccess }: Props) {
  const [form] = Form.useForm();

  return (
    <Drawer
      title="รับสินค้า (Goods Receipt)"
      placement="right"
      width={700}
      open={open}
      onClose={onClose}
      destroyOnClose
    >
      <Form form={form} layout="vertical" initialValues={initialData}>
        <Space>
          <Form.Item name="po_id" label="ใบสั่งซื้อ (PO)" rules={[{ required: true }]}>
            <Select showSearch placeholder="เลือกใบสั่งซื้อ" style={{ width: 300 }} />
          </Form.Item>
          <Form.Item name="gr_date" label="วันที่รับสินค้า" rules={[{ required: true }]}>
            <DatePicker />
          </Form.Item>
        </Space>

        <Card size="small" title="รายการสินค้า">
          <Table
            dataSource={[]}
            columns={[
              { title: 'SKU', dataIndex: 'sku_code' },
              { title: 'ชื่อสินค้า', dataIndex: 'sku_name' },
              { title: 'สั่งซื้อ', dataIndex: 'ordered_qty', width: 80 },
              { title: 'รับแล้ว', dataIndex: 'received_qty', width: 80 },
              { title: 'รับครั้งนี้', dataIndex: 'this_qty', width: 100,
                render: (_, record) => (
                  <InputNumber min={0} max={record.ordered_qty - record.received_qty} />
                )
              },
            ]}
            pagination={false}
            size="small"
          />
        </Card>

        <Form.Item name="notes" label="หมายเหตุ">
          <Input.TextArea rows={2} />
        </Form.Item>
      </Form>

      <Space style={{ width: '100%', justifyContent: 'flex-end', marginTop: 16 }}>
        <Button onClick={onClose}>ยกเลิก</Button>
        <Button type="primary" onClick={handleSubmit}>รับสินค้า</Button>
      </Space>
    </Drawer>
  );
}
```

### 4.2 InventoryTable Component

```typescript
// src/components/Inventory/components/InventoryTable.tsx

import { Table, Tag, Button, Space, Tooltip, Avatar } from 'antd';
import type { ColumnsType } from 'antd/es/table';
import { Edit2, Trash2, ArrowRightLeft, MapPin, Package } from 'lucide-react';
import type { InventoryBalance } from '../../../api/inventoryService';

interface Props {
  data: InventoryBalance[];
  loading: boolean;
  onEdit?: (record: InventoryBalance) => void;
  onAdjust?: (record: InventoryBalance) => void;
  onTransfer?: (record: InventoryBalance) => void;
  selectedRowKeys?: React.Key[];
  onSelectionChange?: (keys: React.Key[]) => void;
}

export function InventoryTable({
  data,
  loading,
  onEdit,
  onAdjust,
  onTransfer,
  selectedRowKeys,
  onSelectionChange,
}: Props) {
  const columns: ColumnsType<InventoryBalance> = [
    {
      title: 'SKU',
      dataIndex: 'sku_code',
      key: 'sku_code',
      width: 120,
      render: (code: string) => (
        <Tag color="purple" style={{ fontFamily: 'monospace' }}>
          {code}
        </Tag>
      ),
    },
    {
      title: 'ชื่อสินค้า',
      dataIndex: 'sku_name',
      key: 'sku_name',
      ellipsis: true,
      render: (name: string) => (
        <div className="flex items-center gap-2">
          <Avatar size="small" icon={<Package />} style={{ backgroundColor: '#722ed1' }} />
          <span>{name}</span>
        </div>
      ),
    },
    {
      title: 'คลังสินค้า',
      dataIndex: 'warehouse_name',
      key: 'warehouse_name',
      width: 150,
      render: (warehouse: string) => (
        <div className="flex items-center gap-1">
          <MapPin size={14} style={{ color: '#8c8c8c' }} />
          <span>{warehouse}</span>
        </div>
      ),
    },
    {
      title: 'จำนวน',
      dataIndex: ['inventory', 'quantity'],
      key: 'quantity',
      width: 100,
      align: 'right',
      render: (qty: number, record) => {
        const available = record.inventory.available_quantity;
        const reserved = record.inventory.reserved_quantity;
        return (
          <div>
            <div style={{ fontWeight: 600, fontSize: 16 }}>
              {available.toLocaleString()}
            </div>
            {reserved > 0 && (
              <div style={{ fontSize: 11, color: '#8c8c8c' }}>
                จอง: {reserved}
              </div>
            )}
          </div>
        );
      },
    },
    {
      title: 'จุดสั่งซื้อ',
      dataIndex: ['inventory', 'reorder_point'],
      key: 'reorder_point',
      width: 100,
      align: 'right',
      render: (point: number) => (
        <span style={{ color: point ? '#faad14' : '#8c8c8c' }}>
          {point || '-'}
        </span>
      ),
    },
    {
      title: 'สถานะ',
      key: 'status',
      width: 100,
      render: (_, record) => {
        const available = record.inventory.available_quantity;
        const reorderPoint = record.inventory.reorder_point;
        if (available <= 0) {
          return <Tag color="error">หมด</Tag>;
        }
        if (available <= reorderPoint) {
          return <Tag color="warning">ต่ำกว่าจุดสั่งซื้อ</Tag>;
        }
        return <Tag color="success">ปกติ</Tag>;
      },
    },
    {
      title: '',
      key: 'actions',
      width: 120,
      fixed: 'right',
      render: (_, record) => (
        <Space size="small">
          <Tooltip title="แก้ไข">
            <Button
              type="text"
              size="small"
              icon={<Edit2 size={16} />}
              onClick={() => onEdit?.(record)}
            />
          </Tooltip>
          <Tooltip title="ปรับปรุงยอด">
            <Button
              type="text"
              size="small"
              icon={<Edit2 size={16} />}
              onClick={() => onAdjust?.(record)}
            />
          </Tooltip>
          <Tooltip title="โอนสินค้า">
            <Button
              type="text"
              size="small"
              icon={<ArrowRightLeft size={16} />}
              onClick={() => onTransfer?.(record)}
            />
          </Tooltip>
        </Space>
      ),
    },
  ];

  const rowSelection = onSelectionChange ? {
    selectedRowKeys,
    onChange: (keys: React.Key[]) => onSelectionChange(keys),
  } : undefined;

  return (
    <Table
      columns={columns}
      dataSource={data}
      rowKey={(record) => `${record.inventory.sku_id}-${record.inventory.warehouse_id}`}
      loading={loading}
      pagination={{
        pageSize: 10,
        showSizeChanger: true,
        showTotal: (total) => `ทั้งหมด ${total} รายการ`,
      }}
      scroll={{ x: 900 }}
      rowSelection={rowSelection}
      className="inventory-table"
      size="middle"
    />
  );
}
```

### 4.3 InventoryFilters Component

```typescript
// src/components/Inventory/components/InventoryFilters.tsx

import { Card, Input, Select, Space, Button, DatePicker } from 'antd';
import { Search, Filter, RefreshCw } from 'lucide-react';
import { WarehouseSelect } from '../../shared/WarehouseSelect/WarehouseSelect';

interface FilterValues {
  search?: string;
  warehouse_id?: string;
  stock_status?: 'all' | 'in_stock' | 'low_stock' | 'out_of_stock';
}

interface Props {
  onFilter: (values: FilterValues) => void;
  onReset: () => void;
  loading?: boolean;
}

export function InventoryFilters({ onFilter, onReset, loading }: Props) {
  const [form] = Form.useForm();

  const handleFinish = (values: FilterValues) => {
    onFilter(values);
  };

  return (
    <Card size="small" className="inventory-filters">
      <Form
        form={form}
        layout="inline"
        onFinish={handleFinish}
        initialValues={{ stock_status: 'all' }}
      >
        <Form.Item name="search" style={{ width: 250 }}>
          <Input
            prefix={<Search size={16} style={{ color: '#8c8c8c' }} />}
            placeholder="ค้นหา SKU หรือชื่อสินค้า..."
            allowClear
          />
        </Form.Item>

        <Form.Item name="warehouse_id" style={{ width: 200 }}>
          <WarehouseSelect placeholder="ทุกคลังสินค้า" allowClear />
        </Form.Item>

        <Form.Item name="stock_status" style={{ width: 180 }}>
          <Select
            prefix={<Filter size={16} style={{ color: '#8c8c8c' }} />}
            options={[
              { value: 'all', label: 'ทุกสถานะ' },
              { value: 'in_stock', label: 'มีสินค้า' },
              { value: 'low_stock', label: 'ต่ำกว่าจุดสั่งซื้อ' },
              { value: 'out_of_stock', label: 'หมดสต็อก' },
            ]}
          />
        </Form.Item>

        <Space>
          <Button type="primary" htmlType="submit" icon={<Filter size={16} />}>
            กรอง
          </Button>
          <Button icon={<RefreshCw size={16} />} onClick={onReset}>
            รีเซ็ต
          </Button>
        </Space>
      </Form>
    </Card>
  );
}
```

---

## 5. การรวม Component ในหน้าหลัก

### 5.1 InventoryBalance.tsx (ตัวอย่างการรวมทั้งหมด)

```typescript
// src/components/Inventory/InventoryBalance/InventoryBalance.tsx

import { Card, Button, Space, Typography } from 'antd';
import { Plus, ArrowRightLeft, Download, RefreshCw } from 'lucide-react';
import { useInventory } from '../../../hooks/useInventory';
import { useInventoryDrawer } from '../../hooks/useInventoryDrawer';
import { InventoryFilters } from '../../components/InventoryFilters';
import { InventoryTable } from '../../components/InventoryTable';
import { AdjustStockDrawer } from '../../drawers/AdjustStockDrawer';
import { TransferStockDrawer } from '../../drawers/TransferStockDrawer';

const { Title } = Typography;

export function InventoryBalance() {
  const { balances, loading, fetchBalances } = useInventory();
  const {
    openDrawer,
    closeDrawer,
    isAdjustOpen,
    isTransferOpen,
    drawerData,
    drawerKey,
  } = useInventoryDrawer();

  const handleFilter = (values: FilterValues) => {
    fetchBalances(values);
  };

  const handleReset = () => {
    fetchBalances();
  };

  return (
    <div className="inventory-balance-page">
      <div className="page-header">
        <Title level={4} className="gradient-text">ยอดสินค้าคงเหลือ</Title>
        <Space>
          <Button icon={<RefreshCw />} onClick={() => fetchBalances()}>
            รีเฟรช
          </Button>
          <Button icon={<Download />} type="default">
            Export
          </Button>
          <Button
            type="primary"
            icon={<Plus />}
            onClick={() => openDrawer('adjust')}
          >
            ปรับปรุงยอด
          </Button>
          <Button
            type="default"
            icon={<ArrowRightLeft />}
            onClick={() => openDrawer('transfer')}
          >
            โอนสินค้า
          </Button>
        </Space>
      </div>

      <InventoryFilters
        onFilter={handleFilter}
        onReset={handleReset}
        loading={loading}
      />

      <Card className="table-card">
        <InventoryTable
          data={balances}
          loading={loading}
          onAdjust={(record) => openDrawer('adjust', {
            adjust: {
              sku_id: record.inventory.sku_id,
              warehouse_id: record.inventory.warehouse_id,
            }
          })}
          onTransfer={(record) => openDrawer('transfer', {
            transfer: {
              from_warehouse_id: record.inventory.warehouse_id,
            }
          })}
        />
      </Card>

      {/* Drawers */}
      <AdjustStockDrawer
        key={drawerKey}
        open={isAdjustOpen}
        onClose={closeDrawer}
        initialData={drawerData.adjust}
        onSuccess={fetchBalances}
      />

      <TransferStockDrawer
        key={`transfer-${drawerKey}`}
        open={isTransferOpen}
        onClose={closeDrawer}
        initialData={drawerData.transfer}
        onSuccess={fetchBalances}
      />
    </div>
  );
}
```

---

## 6. Inbound.tsx (แก้ไขให้ใช้ Drawer แทน Tab)

```typescript
// src/components/Inventory/Inbound/Inbound.tsx (MODIFY)

import { Card, Button, Space, Table, Typography, Tag } from 'antd';
import { Plus, FileText, ShoppingCart, Inbox } from 'lucide-react';
import { useInventoryDrawer } from '../../hooks/useInventoryDrawer';
import { CreatePRDrawer } from '../../drawers/CreatePRDrawer';
import { CreatePODrawer } from '../../drawers/CreatePODrawer';
import { GoodsReceiptDrawer } from '../../drawers/GoodsReceiptDrawer';

const { Title } = Typography;

// ข้อมูลตัวอย่าง PR/PO
const mockPRs = [
  { id: '1', pr_number: 'PR-2024-001', date: '2024-01-15', status: 'pending', items: 3 },
  { id: '2', pr_number: 'PR-2024-002', date: '2024-01-14', status: 'approved', items: 5 },
];

export function Inbound() {
  const {
    openDrawer,
    closeDrawer,
    isCreatePROpen,
    isCreatePOOpen,
    isGoodsReceiptOpen,
    drawerData,
    drawerKey,
  } = useInventoryDrawer();

  return (
    <div className="inbound-page">
      <div className="page-header">
        <Title level={4} className="gradient-text">รับเข้า</Title>
        <Space>
          <Button type="primary" icon={<FileText />} onClick={() => openDrawer('createPR')}>
            สร้าง PR
          </Button>
          <Button type="default" icon={<ShoppingCart />} onClick={() => openDrawer('createPO')}>
            สร้าง PO
          </Button>
          <Button type="default" icon={<Inbox />} onClick={() => openDrawer('goodsReceipt')}>
            รับสินค้า
          </Button>
        </Space>
      </div>

      {/* PR List */}
      <Card title="ใบขอซื้อ (PR)" size="small">
        <Table
          dataSource={mockPRs}
          columns={[
            { title: 'เลขที่', dataIndex: 'pr_number', render: (v) => <Tag>{v}</Tag> },
            { title: 'วันที่', dataIndex: 'date' },
            { title: 'รายการ', dataIndex: 'items', align: 'center' },
            { title: 'สถานะ', dataIndex: 'status', render: (s) => (
              <Tag color={s === 'approved' ? 'green' : 'orange'}>{s}</Tag>
            )},
          ]}
          pagination={false}
          size="small"
        />
      </Card>

      {/* Drawers */}
      <CreatePRDrawer
        key={`pr-${drawerKey}`}
        open={isCreatePROpen}
        onClose={closeDrawer}
        onSuccess={() => {}}
      />

      <CreatePODrawer
        key={`po-${drawerKey}`}
        open={isCreatePOOpen}
        onClose={closeDrawer}
        onSuccess={() => {}}
      />

      <GoodsReceiptDrawer
        key={`gr-${drawerKey}`}
        open={isGoodsReceiptOpen}
        onClose={closeDrawer}
        initialData={drawerData.goodsReceipt}
        onSuccess={() => {}}
      />
    </div>
  );
}
```

---

## 7. Edge Cases และ Error Handling

### 7.1 Loading States
```typescript
// แสดง Skeleton ขณะโหลดข้อมูล
<Table loading={loading} />

// ปุ่ม Loading ขณะ submit
<Button type="primary" htmlType="submit" loading={submitting}>
  บันทึก
</Button>
```

### 7.2 Empty States
```typescript
// แสดงข้อความเมื่อไม่มีข้อมูล
{balances.length === 0 && !loading && (
  <Empty description="ไม่พบรายการสินค้า" image={Empty.PRESENTED_IMAGE_SIMPLE} />
)}
```

### 7.3 Error Handling
```typescript
// แสดง Error message จาก API
{message && (
  <Alert
    type="error"
    message={message}
    closable
    onClose={() => setMessage(null)}
  />
)}
```

### 7.4 Form Validation
```typescript
// ต้องมีอย่างน้อย 1 รายการสินค้าใน PR/PO
form.validateFields().then(values => {
  if (lineItems.length === 0) {
    message.error('กรุณาเพิ่มรายการสินค้าอย่างน้อย 1 รายการ');
    return;
  }
  // proceed
});
```

### 7.5 Confirmation Dialog
```typescript
// ยืนยันก่อนปิด Drawer ที่มีข้อมูล
<Drawer
  title="..."
  open={open}
  onClose={() => {
    if (hasUnsavedChanges) {
      Modal.confirm({
        title: 'มีการเปลี่ยนแปลงที่ยังไม่ได้บันทึก',
        content: 'ต้องการปิดหรือไม่?',
        onOk: onClose,
      });
    } else {
      onClose();
    }
  }}
/>
```

---

## 8. Summary

### 8.1 สิ่งที่ต้องสร้างใหม่ (11 ไฟล์)
1. `hooks/useInventoryDrawer.ts` - Centralized state hook
2. `forms/AdjustStockForm.tsx` - ฟอร์มปรับปรุงยอด
3. `forms/CreatePRForm.tsx` - ฟอร์มสร้าง PR
4. `forms/CreatePOForm.tsx` - ฟอร์มสร้าง PO
5. `forms/GoodsReceiptForm.tsx` - ฟอร์มรับสินค้า
6. `forms/TransferStockForm.tsx` - ฟอร์มโอนสินค้า
7. `drawers/AdjustStockDrawer.tsx` - Drawer ปรับปรุงยอด
8. `drawers/CreatePRDrawer.tsx` - Drawer สร้าง PR
9. `drawers/CreatePODrawer.tsx` - Drawer สร้าง PO
10. `drawers/GoodsReceiptDrawer.tsx` - Drawer รับสินค้า
11. `drawers/TransferStockDrawer.tsx` - Drawer โอนสินค้า
12. `components/InventoryFilters.tsx` - Component ค้นหา/กรอง
13. `components/InventoryTable.tsx` - Component Table หลัก

### 8.2 สิ่งที่ต้องแก้ไข (4 ไฟล์)
1. `InventoryBalance/InventoryBalance.tsx` - รวม Drawers
2. `Inbound/Inbound.tsx` - รวม Drawers
3. `Outbound/Outbound.tsx` - รวม Drawers
4. `List/InventoryList.tsx` - ใช้ Component ใหม่

### 8.3 สิ่งที่ต้องลบ (2 ไฟล์)
1. `Form/InventoryForm.tsx`
2. `Form/InventoryForm.css`

---

## 9. ขั้นตอนการ Implement

### Phase 1: State Management
1. สร้าง `useInventoryDrawer.ts` hook

### Phase 2: Reusable Components
2. สร้าง `InventoryTable.tsx`
3. สร้าง `InventoryFilters.tsx`

### Phase 3: Drawer Components
4. สร้าง `AdjustStockDrawer.tsx`
5. สร้าง `TransferStockDrawer.tsx`
6. สร้าง `CreatePRDrawer.tsx`
7. สร้าง `CreatePODrawer.tsx`
8. สร้าง `GoodsReceiptDrawer.tsx`

### Phase 4: Integration
9. แก้ไข `InventoryBalance.tsx`
10. แก้ไข `Inbound.tsx`
11. แก้ไข `Outbound.tsx`

### Phase 5: Cleanup
12. ลบ `Form/InventoryForm.tsx` และ `.css`

---

*เอกสารนี้จัดทำเพื่อใช้เป็นข้อกำหนดในการพัฒนา UI สำหรับระบบ Inventory Management*
