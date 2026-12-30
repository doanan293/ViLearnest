import { useQuery } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { ApiError } from "@vilearnest/api-client";
import { NextIntlClientProvider } from "next-intl";
import { Component, type ReactNode } from "react";
import { QueryProvider } from "@/components/providers/query-provider";
import en from "@/messages/en.json";

class ErrorPage extends Component<{ children: ReactNode }> {
  override state: { error?: Error } = {};
  static getDerivedStateFromError(error: Error) {
    return { error };
  }
  override render() {
    return this.state.error ? <p>error page</p> : this.props.children;
  }
}

function Courses({ load }: { load: () => Promise<string[]> }) {
  const { data = [] } = useQuery({ queryKey: ["courses"], queryFn: load });
  return <p>{data.length} courses</p>;
}

describe("QueryProvider", () => {
  it("shows the error page, at once, when data cannot be loaded", async () => {
    jest.spyOn(console, "error").mockImplementation(() => {});
    const load = jest.fn().mockRejectedValue(new ApiError(404, "COURSE_NOT_FOUND", "detail"));

    render(
      <NextIntlClientProvider locale="en" messages={en}>
        <QueryProvider>
          <ErrorPage>
            <Courses load={load} />
          </ErrorPage>
        </QueryProvider>
      </NextIntlClientProvider>,
    );

    expect(await screen.findByText("error page")).toBeInTheDocument();
    expect(load).toHaveBeenCalledTimes(1);
  });
});
