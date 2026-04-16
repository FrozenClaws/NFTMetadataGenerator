import { BrowserRouter, Routes, Route } from "react-router-dom";
import Navbar from "./components/NavBar";
import KeyGen from "./pages/KeyGen";
import BatchGen from "./pages/BatchGen";

function App() {
  return (
    <BrowserRouter>
      <Navbar />

      <Routes>
        <Route path="/" element={<KeyGen />} />
        <Route path="/batch" element={<BatchGen />} />
      </Routes>
    </BrowserRouter>
  );
}

export default App;