import { useState } from "react";
import { generateBatch } from "../services/tauri";
import "bootstrap/dist/css/bootstrap.min.css";

export default function BatchGen() {
  const [form, setForm] = useState({
    batchId: "",
    productId: "",
    quantity: "",
    manufacturer: "",
    gtin: "",
    mfgDate: "",
    expiryDate: "",
    storagePath: "",
    privateKeyPath: "",
    cartonsPerCase: "",
    casesPerPallet: "",
  });

  const [msg, setMsg] = useState("");
  const [loading, setLoading] = useState(false);

  const handleChange = (key: string, value: string) => {
    setForm({ ...form, [key]: value });
  };

  const handleSubmit = async () => {
    try {
      if (!form.cartonsPerCase || !form.casesPerPallet) {
        setMsg("Please fill packaging fields");
        return;
      }

      setLoading(true);
      setMsg("");

      const input = {
        batch_id: form.batchId,
        product_quantity: Number(form.quantity),
        manufacturer_name: form.manufacturer,
        gtin: form.gtin,
        mfg_date: form.mfgDate,
        expiry_date: form.expiryDate,
        storage_path: form.storagePath,
        private_key_path: form.privateKeyPath,
        cartons_per_case: Number(form.cartonsPerCase),
        cases_per_pallet: Number(form.casesPerPallet),
      };

      const res = await generateBatch(input);
      setMsg("Success: " + String(res));
    } catch (err) {
      setMsg("Error: " + err);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="container py-4">
      <div className="card shadow">
        <div className="card-body">
          <h3 className="card-title mb-4">📦 Batch Generation</h3>

          {/* Product Info */}
          <h5 className="mb-3">Product Info</h5>
          <div className="row g-3">
            {[
              ["batchId", "Batch ID"],
              ["quantity", "Quantity", "number"],
              ["manufacturer", "Manufacturer"],
              ["gtin", "GTIN"],
              ["mfgDate", "Manufacturing Date", "date"],
              ["expiryDate", "Expiry Date", "date"],
              ["storagePath", "Storage Path"],
              ["privateKeyPath", "Private Key Path"],
            ].map(([key, label, type]) => (
              <div className="col-md-6" key={key}>
                <label className="form-label">{label}</label>
                <input
                  type={(type as string) || "text"}
                  className="form-control"
                  placeholder={label as string}
                  value={(form as any)[key]}
                  onChange={(e) => handleChange(key as string, e.target.value)}
                />
              </div>
            ))}
          </div>

          {/* Packaging */}
          <h5 className="mt-4 mb-3">Packaging Configuration</h5>
          <div className="row g-3">
            <div className="col-md-6">
              <label className="form-label">Cartons per Case</label>
              <input
                type="number"
                className="form-control"
                value={form.cartonsPerCase}
                onChange={(e) => handleChange("cartonsPerCase", e.target.value)}
              />
            </div>

            <div className="col-md-6">
              <label className="form-label">Cases per Pallet</label>
              <input
                type="number"
                className="form-control"
                value={form.casesPerPallet}
                onChange={(e) => handleChange("casesPerPallet", e.target.value)}
              />
            </div>
          </div>

          {/* Button */}
          <div className="mt-4 d-flex align-items-center gap-3">
            <button
              className="btn btn-primary"
              onClick={handleSubmit}
              disabled={loading}
            >
              {loading ? "Generating..." : "Generate Batch"}
            </button>

            {msg && (
              <div
                className={`alert mb-0 py-2 px-3 ${
                  msg.startsWith("Error") ? "alert-danger" : "alert-success"
                }`}
              >
                {msg}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}