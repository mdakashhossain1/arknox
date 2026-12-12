// Set new default font family and font color to mimic Bootstrap's default styling
Chart.defaults.global.defaultFontFamily = 'Nunito', '-apple-system,system-ui,BlinkMacSystemFont,"Segoe UI",Roboto,"Helvetica Neue",Arial,sans-serif';
Chart.defaults.global.defaultFontColor = '#858796';

// Project Status Distribution Pie Chart
document.addEventListener('DOMContentLoaded', function() {
  var ctx = document.getElementById("projectStatusPieChart");
  if (!ctx) {
    console.error("Project status chart canvas element not found");
    return;
  }
  
  // Get the data from the data attributes
  var activeCount = parseInt(ctx.getAttribute('data-active-count') || 0);
  var completedCount = parseInt(ctx.getAttribute('data-completed-count') || 0);
  var holdCount = parseInt(ctx.getAttribute('data-hold-count') || 0);
  
  // Ensure we have valid data (use 1 as minimum to avoid empty chart)
  activeCount = activeCount || 1;
  completedCount = completedCount || 1;
  holdCount = holdCount || 1;
  
  console.log("Project status chart data:", { active: activeCount, completed: completedCount, hold: holdCount });
  
  var myPieChart = new Chart(ctx, {
    type: 'doughnut',
    data: {
      labels: ["Active Projects", "Completed Projects", "On-Hold Projects"],
      datasets: [{
        data: [activeCount, completedCount, holdCount],
        backgroundColor: ['#4e73df', '#1cc88a', '#f6c23e'],
        hoverBackgroundColor: ['#2e59d9', '#17a673', '#dda20a'],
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
