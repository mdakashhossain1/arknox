<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Error Page with Search</title>
  <style>
    body, html {
      margin: 0;
      padding: 0;
      width: 100%;
      height: 100%;
      font-family: 'Open Sans', sans-serif;
      background: linear-gradient(to bottom right, #6200c4, #ed6f00);
      display: flex;
      justify-content: center;
      align-items: center;
    }

    .error-container {
      display: flex;
      flex-direction: column;
      justify-content: center;
      align-items: center;
      color: #fff;
      text-align: center;
      user-select: none;
      cursor: pointer;
    }

    .error-code span {
      font-size: 6rem;
      font-weight: bold;
      margin: 0 0.2rem;
      animation: wave 1s ease-in-out infinite;
    }

    @keyframes wave {
      0%, 100% {
        transform: translateY(0);
      }
      50% {
        transform: translateY(-10px);
      }
    }

    .error-title {
      font-size: 3rem;
      margin: 1rem 0;
    }

    .error-message {
      font-size: 1.2rem;
      margin: 0.5rem 0;
    }

    .search-icon {
      position: absolute;
      width: 40px;
      height: 40px;
      background-color: rgba(105, 205, 255, 0.5);
      border: solid 4px #fffb8c;
      border-radius: 50%;
      pointer-events: none;
      transform: rotate(-38deg);
      transition: all 0.3s;
    }

    .search-window {
      position: absolute;
      width: calc(100vw - 4rem);
      height: calc(100vh - 4rem);
      top: 2rem;
      left: 2rem;
      background-color: rgba(255, 255, 255, 0.7);
      border-radius: 20px;
      display: flex;
      flex-direction: column;
      box-shadow: 10px 20px 30px rgba(0, 0, 0, 0.7);
      padding: 1rem;
      display: none;
    }

    .search-window input[type="text"] {
      width: 100%;
      padding: 10px;
      border: none;
      outline: none;
      font-size: 1.2rem;
      background: rgba(255, 255, 255, 0.8);
      margin-bottom: 1rem;
    }

    .search-window button {
      padding: 10px 20px;
      background-color: #6200c4;
      color: white;
      border: none;
      font-size: 1.2rem;
      cursor: pointer;
    }

    .search-results {
      flex-grow: 1;
      overflow-y: auto;
      margin-top: 1rem;
    }

    .search-results .result {
      background: rgba(255, 255, 255, 0.9);
      padding: 10px;
      margin-bottom: 10px;
      border-radius: 5px;
    }

    .result-title {
      font-size: 1.4rem;
      color: #333;
      text-decoration: none;
    }

    .result-description {
      font-size: 1rem;
      color: #666;
    }
  </style>
</head>
<body>
  <div class="error-container">
    <div class="error-code">
      <span>4</span>
      <span>0</span>
      <span>4</span>
    </div>
    <div class="error-title">ERROR</div>
    <div class="error-message">PAGE NOT FOUND</div>
    <div class="error-message">You just visited a non-existing page.</div>
    <div class="error-message">Click anywhere to search.</div>
  </div>

  <div class="search-icon" id="searchIcon"></div>

  <div class="search-window" id="searchWindow">
    <input type="text" id="searchInput" placeholder="Enter your keyword here...">
    <button onclick="closeSearch()">Close</button>
    <div class="search-results" id="searchResults"></div>
  </div>

  <script>
    const searchIcon = document.getElementById('searchIcon');
    const searchWindow = document.getElementById('searchWindow');
    const searchInput = document.getElementById('searchInput');
    const searchResults = document.getElementById('searchResults');
    
    const searchData = [
      { Name: 'Lion', Description: 'A large, powerful animal known as the king of the jungle.' },
      { Name: 'Elephant', Description: 'The largest land animal with a trunk.' },
      { Name: 'Tiger', Description: 'A fierce wild cat with black stripes.' }
    ];

    document.body.addEventListener('mousemove', moveSearchIcon);
    document.body.addEventListener('click', showSearchWindow);

    function moveSearchIcon(event) {
      const iconSize = 20;
      searchIcon.style.top = `${event.clientY - iconSize}px`;
      searchIcon.style.left = `${event.clientX - iconSize}px`;
      searchIcon.style.display = 'block';
    }

    function showSearchWindow(event) {
      searchIcon.style.display = 'none';
      searchWindow.style.display = 'flex';
      searchWindow.style.top = `${event.clientY}px`;
      searchWindow.style.left = `${event.clientX}px`;
      searchInput.focus();
    }

    searchInput.addEventListener('input', function () {
      const keyword = searchInput.value.toLowerCase();
      const filteredData = searchData.filter(item =>
        item.Name.toLowerCase().includes(keyword) || item.Description.toLowerCase().includes(keyword)
      );

      searchResults.innerHTML = '';
      if (filteredData.length) {
        filteredData.forEach(item => {
          const resultDiv = document.createElement('div');
          resultDiv.classList.add('result');
          resultDiv.innerHTML = `<div class="result-title">${item.Name}</div><div class="result-description">${item.Description}</div>`;
          searchResults.appendChild(resultDiv);
        });
      } else {
        searchResults.innerHTML = '<div class="result">No results found</div>';
      }
    });

    function closeSearch() {
      searchWindow.style.display = 'none';
    }
  </script>
</body>
</html>
