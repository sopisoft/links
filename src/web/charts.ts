import {
  ArcElement,
  BarController,
  BarElement,
  CategoryScale,
  Chart,
  DoughnutController,
  Legend,
  LinearScale,
  LineController,
  LineElement,
  PointElement,
  Tooltip,
} from "chart.js";

Chart.register(
  ArcElement,
  BarController,
  BarElement,
  CategoryScale,
  DoughnutController,
  Legend,
  LinearScale,
  LineController,
  LineElement,
  PointElement,
  Tooltip,
);

const colors = getComputedStyle(document.documentElement);
const ink = colors.getPropertyValue("--ink").trim();
const grid = colors.getPropertyValue("--line").trim();
const accent = colors.colorScheme === "dark" ? "#ff84be" : "#aa3a75";
const devicePixelRatio = Math.max(2, window.devicePixelRatio);
const palette = ["#b94d86", "#8274bc", "#514488", "#8f8d99", "#d18665"];

for (const canvas of document.querySelectorAll<HTMLCanvasElement>("[data-chart]")) {
  const series: [string, number][] = JSON.parse(canvas.dataset.series ?? "[]");
  const labels = series.map(([label]) => label);
  const counts = series.map(([, count]) => count);
  const kind = canvas.dataset.chart;
  const frame = canvas.parentElement;
  if (!frame || !counts.some((count) => count > 0)) continue;

  frame.hidden = false;
  try {
    if (kind === "doughnut") {
      new Chart(canvas, {
        type: "doughnut",
        data: { labels, datasets: [{ data: counts, backgroundColor: palette, borderWidth: 0 }] },
        options: {
          responsive: true,
          devicePixelRatio,
          maintainAspectRatio: false,
          animation: false,
          cutout: "39%",
          plugins: {
            legend: {
              position: window.matchMedia("(min-width: 820px)").matches ? "right" : "bottom",
              labels: { color: ink, usePointStyle: true },
            },
          },
        },
      });
    } else {
      const horizontal = kind === "ranking";
      const histogram = kind === "histogram";
      new Chart(canvas, {
        type: kind === "trend" ? "line" : "bar",
        data: {
          labels,
          datasets: [
            {
              data: counts,
              borderColor: accent,
              backgroundColor: accent,
              ...(histogram ? { categoryPercentage: 1, barPercentage: 1 } : {}),
            },
          ],
        },
        options: {
          responsive: true,
          devicePixelRatio,
          maintainAspectRatio: false,
          animation: false,
          indexAxis: horizontal ? "y" : "x",
          plugins: { legend: { display: false } },
          scales: {
            x: {
              grid: { color: grid },
              ticks: {
                color: ink,
                maxRotation: 0,
                precision: horizontal ? 0 : undefined,
                align: "inner",
              },
              beginAtZero: horizontal,
            },
            y: {
              grid: { color: grid },
              ticks: { color: ink, precision: horizontal ? undefined : 0, autoSkip: !horizontal },
              beginAtZero: !horizontal,
            },
          },
        },
      });
    }
  } catch {
    frame.hidden = true;
  }
}
