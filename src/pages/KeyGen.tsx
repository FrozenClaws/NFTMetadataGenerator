import { useState } from "react";
import { generateKeys } from "../services/tauri";
import "bootstrap/dist/css/bootstrap.min.css";

export default function KeyGen() {
  const [path, setPath] = useState("");
  const [msg, setMsg] = useState("");
  const [loading, setLoading] = useState(false);

  const handleGenerate = async () => {
    try {
      if (!path) {
        setMsg("Please enter a folder path");
        return;
      }

      setLoading(true);
      setMsg("");

      const res = await generateKeys(path);
      setMsg("Success: " + String(res));
    } catch (err) {
      setMsg("Error: " + err);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="container py-4">
      <div className="card shadow border-0">
        <div className="card-body">
          <h3 className="card-title mb-4">🔐 Key Generation</h3>

          {/* Input Section */}
          <div className="mb-4">
            <label className="form-label text-muted small">
              Folder Path
            </label>
            <input
              type="text"
              className="form-control"
              placeholder = "Select folder path"
              value={path}
              onChange={(e) => setPath(e.target.value)}
            />
            <div className="form-text">
              Provide the directory where keys will be stored.
            </div>
          </div>

          {/* Action */}
          <div className="d-flex align-items-center gap-3">
            <button
              className="btn btn-primary px-4"
              onClick={handleGenerate}
              disabled={loading}
            >
              {loading ? "Generating..." : "Generate Keys"}
            </button>

            {msg && (
              <div
                className={`alert mb-0 py-2 px-3 ${
                  msg.startsWith("Error")
                    ? "alert-danger"
                    : "alert-success"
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