(function () {
  const hljs = window.hljs;

  if (!hljs || hljs.highlightElement) {
    return;
  }

  hljs.highlightElement = hljs.highlightBlock.bind(hljs);
})();
