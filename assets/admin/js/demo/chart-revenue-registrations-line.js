// Set new default font family and font color to mimic Bootstrap's default styling
Chart.defaults.global.defaultFontFamily = 'Nunito', '-apple-system,system-ui,BlinkMacSystemFont,"Segoe UI",Roboto,"Helvetica Neue",Arial,sans-serif';
Chart.defaults.global.defaultFontColor = '#858796';

// Monthly Revenue and User Registrations Line Chart
document.addEventListener('DOMContentLoaded', function() {
  var ctx = document.getElementById("revenueRegistrationsChart");
  if (!ctx) {
    console.error("Revenue and registrations chart canvas element not found");
    return;
  }
  
  // Get the data from the data attributes
  var chartData = JSON.parse(ctx.getAttribute('data-chart-data') || '{}');
  
  // Extract data
  var months = chartData.months || [];
  var revenue = chartData.revenue || [];
  var registrations = chartData.registrations || [];
  
  // Ensure we have valid data
  if (months.length === 0 || revenue.length === 0 || registrations.length === 0) {
    console.error("No revenue and registrations data available");
    return;
  }
  
  console.log("Revenue and registrations chart data:", chartData);
  
  // Calculate max values for scales
  var maxRevenue = Math.max(...revenue) * 1.2;
  var maxRegistrations = Math.max(...registrations) * 1.2;
  
  var myLineChart = new Chart(ctx, {
    type: 'line',
    data: {
      labels: months,
      datasets: [
        {
          label: "Revenue",
          lineTension: 0.3,
          backgroundColor: "rgba(78, 115, 223, 0.05)",
          borderColor: "rgba(78, 115, 223, 1)",
          pointRadius: 3,
          pointBackgroundColor: "rgba(78, 115, 223, 1)",
          pointBorderColor: "rgba(78, 115, 223, 1)",
          pointHoverRadius: 3,
          pointHoverBackgroundColor: "rgba(78, 115, 223, 1)",
          pointHoverBorderColor: "rgba(78, 115, 223, 1)",
          pointHitRadius: 10,
          pointBorderWidth: 2,
          data: revenue,
          yAxisID: 'y-axis-1',
        },
        {
          label: "Registrations",
          lineTension: 0.3,
          backgroundColor: "rgba(28, 200, 138, 0.05)",
          borderColor: "rgba(28, 200, 138, 1)",
          pointRadius: 3,
          pointBackgroundColor: "rgba(28, 200, 138, 1)",
          pointBorderColor: "rgba(28, 200, 138, 1)",
          pointHoverRadius: 3,
          pointHoverBackgroundColor: "rgba(28, 200, 138, 1)",
          pointHoverBorderColor: "rgba(28, 200, 138, 1)",
          pointHitRadius: 10,
          pointBorderWidth: 2,
          data: registrations,
          yAxisID: 'y-axis-2',
        }
      ],
    },
    options: {
      responsive: true,
      maintainAspectRatio: false,
      layout: {
        padding: {
          left: 10,
          right: 25,
          top: 25,
          bottom: 0
        }
      },
      scales: {
        xAxes: [{
          time: {
            unit: 'month'
          },
          gridLines: {
            display: false,
            drawBorder: false
          },
          ticks: {
            maxTicksLimit: 12
          }
        }],
        yAxes: [
          {
            id: 'y-axis-1',
            position: 'left',
            ticks: {
              maxTicksLimit: 5,
              padding: 10,
              callback: function(value, index, values) {
                return '₹' + value.toLocaleString();
              }
            },
            gridLines: {
              color: "rgb(234, 236, 244)",
              zeroLineColor: "rgb(234, 236, 244)",
              drawBorder: false,
              borderDash: [2],
              zeroLineBorderDash: [2]
            },
            scaleLabel: {
              display: true,
              labelString: 'Revenue (₹)'
            }
          },
          {
            id: 'y-axis-2',
            position: 'right',
            ticks: {
              maxTicksLimit: 5,
              padding: 10,
              beginAtZero: true,
              callback: function(value, index, values) {
                return value;
              }
            },
            gridLines: {
              display: false
            },
            scaleLabel: {
              display: true,
              labelString: 'User Registrations'
            }
          }
        ],
      },
      legend: {
        display: true,
        position: 'top'
      },
      tooltips: {
        backgroundColor: "rgb(255,255,255)",
        bodyFontColor: "#858796",
        titleMarginBottom: 10,
        titleFontColor: '#6e707e',
        titleFontSize: 14,
        borderColor: '#dddfeb',
        borderWidth: 1,
        xPadding: 15,
        yPadding: 15,
        displayColors: false,
        intersect: false,
        mode: 'index',
        caretPadding: 10,
        callbacks: {
          label: function(tooltipItem, chart) {
            var datasetLabel = chart.datasets[tooltipItem.datasetIndex].label || '';
            if (tooltipItem.datasetIndex === 0) {
              return datasetLabel + ': ₹' + tooltipItem.yLabel.toLocaleString();
            } else {
              return datasetLabel + ': ' + tooltipItem.yLabel;
            }
          }
        }
      }
    }
  });
});
