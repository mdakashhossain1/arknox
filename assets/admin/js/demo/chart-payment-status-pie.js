// Set new default font family and font color to mimic Bootstrap's default styling
Chart.defaults.global.defaultFontFamily = 'Nunito', '-apple-system,system-ui,BlinkMacSystemFont,"Segoe UI",Roboto,"Helvetica Neue",Arial,sans-serif';
Chart.defaults.global.defaultFontColor = '#858796';

// Payment Status Pie Chart
document.addEventListener('DOMContentLoaded', function() {
  var ctx = document.getElementById("paymentStatusPieChart");
  if (!ctx) {
    console.error("Payment status chart canvas element not found");
    return;
  }

  // Get the data from the data attributes
  var successPaymentsCount = parseInt(ctx.getAttribute('data-success-count') || 0);
  var pendingPaymentsCount = parseInt(ctx.getAttribute('data-pending-count') || 0);

  // Ensure we have valid data (use 1 as minimum to avoid empty chart)
  successPaymentsCount = successPaymentsCount || 1;
  pendingPaymentsCount = pendingPaymentsCount || 1;

  console.log("Payment status chart data:", { success: successPaymentsCount, pending: pendingPaymentsCount });

  var myPieChart = new Chart(ctx, {
    type: 'doughnut',
    data: {
      labels: ["Success Payments", "Pending Payments"],
      datasets: [{
        data: [successPaymentsCount, pendingPaymentsCount],
        backgroundColor: ['#1cc88a', '#f6c23e'],
        hoverBackgroundColor: ['#17a673', '#dda20a'],
        hoverBorderColor: "rgba(234, 236, 244, 1)",
      }],
    },
    options: {
      responsive: true,
      maintainAspectRatio: false,
      tooltips: {
        enabled: true,
        backgroundColor: "rgb(255,255,255)",
        bodyFontColor: "#858796",
        borderColor: '#dddfeb',
        borderWidth: 1,
        xPadding: 15,
        yPadding: 15,
        displayColors: false,
        caretPadding: 10,
        callbacks: {
          label: function(tooltipItem, data) {
            var dataset = data.datasets[tooltipItem.datasetIndex];
            var total = dataset.data.reduce(function(previousValue, currentValue) {
              return previousValue + currentValue;
            });
            var currentValue = dataset.data[tooltipItem.index];
            var percentage = Math.floor(((currentValue/total) * 100)+0.5);
            return data.labels[tooltipItem.index] + ': ' + currentValue + ' (' + percentage + '%)';
          }
        }
      },
      legend: {
        display: true,
        position: 'bottom'
      },
      animation: {
        animateScale: true,
        animateRotate: true
      },
      cutoutPercentage: 70,
    },
  });
});
