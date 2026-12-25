(function () {
  var MANIFEST = "media/gallery/manifest.json";

  var SECTIONS = [
    { key: "2d", en: "2D Charts", fr: "Graphiques 2D" },
    { key: "3d", en: "3D Charts", fr: "Graphiques 3D" },
    { key: "map", en: "Map Charts", fr: "Cartes" },
  ];

  var COUNT_LABEL = {
    en: "chart families, each preview rendered with SeraPlot",
    fr: "familles de graphiques, chaque aperçu rendu avec SeraPlot",
  };


  function rooted(path) {
    return (window.path_to_root || "") + path;
  }


  function element(tag, className, text) {
    var node = document.createElement(tag);

    if (className) {
      node.className = className;
    }

    if (text) {
      node.textContent = text;
    }

    return node;
  }


  function preview(entry, size) {
    var img = element("img", "sp-sc-img");

    img.src = rooted(entry.src);
    img.alt = entry.title;
    img.loading = "lazy";
    img.decoding = "async";
    img.width = size[0];
    img.height = size[1];

    return img;
  }


  function card(entry, size) {
    var wrap = element("a", "sp-sc-card");
    var viewport = element("div", "sp-sc-viewport");
    var body = element("div", "sp-sc-cardbody");

    wrap.href = rooted(entry.href);

    viewport.appendChild(preview(entry, size));

    body.appendChild(element("span", "sp-sc-title", entry.title));
    body.appendChild(element("span", "sp-sc-arrow", "→"));

    wrap.appendChild(viewport);
    wrap.appendChild(body);

    return wrap;
  }


  function section(root, heading, entries, size) {
    if (!entries.length) {
      return;
    }

    var block = element("div", "sp-sc-section");
    var grid = element("div", "sp-sc-grid");

    entries.forEach(function (entry) {
      grid.appendChild(card(entry, size));
    });

    block.appendChild(element("h3", "", heading));
    block.appendChild(grid);
    root.appendChild(block);
  }


  function build(root, lang, manifest) {
    var entries = manifest.entries || [];
    var size = manifest.size || [960, 540];
    var intro = element("div", "sp-sc-intro");

    root.innerHTML = "";

    intro.appendChild(
      element("p", "sp-sc-count", entries.length + " " + COUNT_LABEL[lang])
    );

    root.appendChild(intro);

    SECTIONS.forEach(function (spec) {
      var picked = entries.filter(function (entry) {
        return entry.section === spec.key;
      });

      section(root, spec[lang], picked, size);
    });
  }


  function roots() {
    return [
      { node: document.getElementById("sp-showcase-en"), lang: "en" },
      { node: document.getElementById("sp-showcase-fr"), lang: "fr" },
    ].filter(function (root) {
      return root.node;
    });
  }


  function init() {
    var found = roots();

    if (!found.length) {
      return;
    }

    fetch(rooted(MANIFEST))
      .then(function (response) {
        return response.ok ? response.json() : null;
      })
      .then(function (manifest) {
        if (!manifest) {
          return;
        }

        found.forEach(function (root) {
          build(root.node, root.lang, manifest);
        });
      })
      .catch(function () {});
  }


  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
