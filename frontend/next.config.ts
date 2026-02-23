import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // Run frontend on port 3001 to avoid collision with Rust backend on 3000
  devIndicators: false,
};

export default nextConfig;
