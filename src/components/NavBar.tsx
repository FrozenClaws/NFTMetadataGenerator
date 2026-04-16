import { NavLink } from "react-router-dom";
import "bootstrap/dist/css/bootstrap.min.css";
import "bootstrap/dist/js/bootstrap.bundle.min.js";

export default function Navbar() {
  return (
    <nav className="navbar navbar-expand-lg navbar-dark bg-dark shadow-sm">
      <div className="container-fluid">
        {/* Brand */}
        <span className="navbar-brand fw-semibold">
          📦 Supply Chain Tool
        </span>

        {/* Mobile toggle */}
        <button
          className="navbar-toggler"
          type="button"
          data-bs-toggle="collapse"
          data-bs-target="#navbarNav"
        >
          <span className="navbar-toggler-icon"></span>
        </button>

        {/* Links */}
        <div className="collapse navbar-collapse" id="navbarNav">
          <ul className="navbar-nav ms-auto">
            <li className="nav-item">
              <NavLink
                to="/"
                className={({ isActive }) =>
                  "nav-link " + (isActive ? "active fw-semibold" : "")
                }
              >
                🔑 Key Generation
              </NavLink>
            </li>

            <li className="nav-item">
              <NavLink
                to="/batch"
                className={({ isActive }) =>
                  "nav-link " + (isActive ? "active fw-semibold" : "")
                }
              >
                📦 Batch Generation
              </NavLink>
            </li>
          </ul>
        </div>
      </div>
    </nav>
  );
}