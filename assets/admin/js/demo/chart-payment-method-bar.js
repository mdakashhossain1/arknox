// Set new default font family and font color to mimic Bootstrap's default styling
Chart.defaults.global.defaultFontFamily = 'Nunito', '-apple-system,system-ui,BlinkMacSystemFont,"Segoe UI",Roboto,"Helvetica Neue",Arial,sans-serif';
Chart.defaults.global.defaultFontColor = '#858796';

// Payment Method Distribution Bar Chart
document.addEventListener('DOMContentLoaded', function() {
  var ctx = document.getElementById("paymentMethodBarChart");
  if (!ctx) {
    console.error("Payment method chart canvas element not found");
    return;
  }
  
  // Get the data from the data attributes
  var paymentData = JSON.parse(ctx.getAttribute('data-payment-methods') || '{}');
  
  // Extract labels and data
  var labels = Object.keys(paymentData);
  var data = Object.values(paymentData);
  
  // Ensure we have valid data
  if (labels.length === 0 || data.length === 0) {
    console.error("No payment method data available");
    return;
  }
  
  console.log("Payment method chart data:", paymentData);
  
  // Generate colors for each payment method
  var backgroundColors = [];
  var hoverBackgroundColors = [];
  
  // Color palette
  var colorPalette = [
    ['rgba(231, 74, 59, 0.8)', 'rgba(231, 74, 59, 1)'],     // Red
    ['rgba(78, 115, 223, 0.8)', 'rgba(78, 115, 223, 1)'],   // Blue
    ['rgba(28, 200, 138, 0.8)', 'rgba(28, 200, 138, 1)'],   // Green
    ['rgba(246, 194, 62, 0.8)', 'rgba(246, 194, 62, 1)'],   // Yellow
    ['rgba(54, 185, 204, 0.8)', 'rgba(54, 185, 204, 1)'],   // Cyan
    ['rgba(133, 135, 150, 0.8)', 'rgba(133, 135, 150, 1)']  // Gray
  ];
  
  for (var i = 0; i < labels.length; i++) {
    var colorIndex = i % colorPalette.length;
    backgroundColors.push(colorPalette[colorIndex][0]);
    hoverBackgroundColors.push(colorPalette[colorIndex][1]);
  }
  
  var myBarChart = new Chart(ctx, {
    type: 'horizontalBar',
    data: {
      labels: labels,
      datasets: [{
        label: "Projects",
        backgroundColor: backgroundColors,
        hoverBackgroundColor: hoverBackgroundColors,
        borderColor: backgroundColors,
        data: data,
      }],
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
          gridLines: {
            display: false,
            drawBorder: false
          },
          ticks: {
            beginAtZero: true,
            maxTicksLimit: 5
          },
          maxBarThickness: 25,
        }],
        yAxes: [{
          ticks: {
            maxTicksLimit: 10,
            padding: 10
          },
          gridLines: {
            color: "rgb(234, 236, 244)",
            zeroLineColor: "rgb(234, 236, 244)",
            drawBorder: false,
            borderDash: [2],
            zeroLineBorderDash: [2]
          }
        }],
      },
      legend: {
        display: false
      },
      tooltips: {
        titleMarginBottom: 10,
        titleFontColor: '#6e707e',
        titleFontSize: 14,
        backgroundColor: "rgb(255,255,255)",
        bodyFontColor: "#858796",
        borderColor: '#dddfeb',
        borderWidth: 1,
        xPadding: 15,
        yPadding: 15,
        displayColors: false,
        caretPadding: 10,
        callbacks: {
          label: function(tooltipItem, chart) {
            var datasetLabel = chart.datasets[tooltipItem.datasetIndex].label || '';
            return datasetLabel + ': ' + tooltipItem.xLabel;
          }
        }
      },
    }
  });
});
