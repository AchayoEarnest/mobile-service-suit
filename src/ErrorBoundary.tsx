import { Component, type ReactNode } from "react";

export default class ErrorBoundary extends Component<{ children: ReactNode }, { error: string }> {
  state = { error: "" };
  static getDerivedStateFromError(error: unknown) { return { error: String(error) }; }
  render() {
    return this.state.error
      ? <p role="alert">This page hit a problem: {this.state.error}. Choose another page, then come back.</p>
      : this.props.children;
  }
}
