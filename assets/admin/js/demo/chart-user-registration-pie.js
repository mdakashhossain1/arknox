// Set new default font family and font color to mimic Bootstrap's default styling
Chart.defaults.global.defaultFontFamily = 'Nunito', '-apple-system,system-ui,BlinkMacSystemFont,"Segoe UI",Roboto,"Helvetica Neue",Arial,sans-serif';
Chart.defaults.global.defaultFontColor = '#858796';

// User Registration Distribution Pie Chart
document.addEventListener('DOMContentLoaded', function() {
  var ctx = document.getElementById("userRegistrationPieChart");
  if (!ctx) {
    console.error("User registration pie chart canvas element not found");
    return;
  }
  
  // Get the data from the data attributes
  var registrationData = JSON.parse(ctx.getAttribute('data-registration-distribution') || '{}');
  
  // Extract labels and data
  var labels = Object.keys(registrationData);
  var data = Object.values(registrationData);
  
  // Ensure we have valid data
  if (labels.length === 0 || data.length === 0) {
    console.error("No user registration distribution data available");
    return;
  }
  
  console.log("User registration distribution chart data:", registrationData);
  
  // Generate colors for each month
  var backgroundColors = [];
  var hoverBackgroundColors = [];
  
  // Color palette
  var colorPalette = [
    ['rgba(78, 115, 223, 0.8)', 'rgba(78, 115, 223, 1)'],   // Blue
    ['rgba(28, 200, 138, 0.8)', 'rgba(28, 200, 138, 1)'],   // Green
    ['rgba(246, 194, 62, 0.8)', 'rgba(246, 194, 62, 1)'],   // Yellow
    ['rgba(231, 74, 59, 0.8)', 'rgba(231, 74, 59, 1)'],     // Red
    ['rgba(54, 185, 204, 0.8)', 'rgba(54, 185, 204, 1)'],   // Cyan
    ['rgba(133, 135, 150, 0.8)', 'rgba(133, 135, 150, 1)'], // Gray
    ['rgba(105, 0, 132, 0.8)', 'rgba(105, 0, 132, 1)'],     // Purple
    ['rgba(0, 128, 128, 0.8)', 'rgba(0, 128, 128, 1)'],     // Teal
    ['rgba(255, 159, 64, 0.8)', 'rgba(255, 159, 64, 1)'],   // Orange
    ['rgba(75, 192, 192, 0.8)', 'rgba(75, 192, 192, 1)'],   // Light Blue
    ['rgba(153, 102, 255, 0.8)', 'rgba(153, 102, 255, 1)'], // Lavender
    ['rgba(255, 99, 132, 0.8)', 'rgba(255, 99, 132, 1)']    // Pink
  ];
  
  for (var i = 0; i < labels.length; i++) {
    var colorIndex = i % colorPalette.length;
    backgroundColors.push(colorPalette[colorIndex][0]);
    hoverBackgroundColors.push(colorPalette[colorIndex][1]);
  }
  
  var myPieChart = new Chart(ctx, {
    type: 'pie',
    data: {
      labels: labels,
      datasets: [{
        data: data,
        backgroundColor: backgroundColors,
        hoverBackgroundColor: hoverBackgroundColors,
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
        position: 'right'
      },
      animation: {
        animateScale: true,
        animateRotate: true
      },
    },
  });
});
