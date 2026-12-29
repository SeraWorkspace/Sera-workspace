(function () {
    'use strict';

    var API = 'https://api.github.com/repos/';
    var VERSION = /^v?(\d+\.\d+\.\d+)$/;

    class ReleaseLinks {
        constructor(root) {
            this.root = root;
            this.repo = root.getAttribute('data-release');
            this.version = root.getAttribute('data-version');
        }

        start() {
            fetch(API + this.repo + '/releases?per_page=1')
                .then(function (answer) { return answer.ok ? answer.json() : []; })
                .then(this.apply.bind(this))
                .catch(function () {});
        }

        apply(releases) {
            var release = releases[0];
            var found = release && VERSION.exec(release.tag_name);

            if (!found || found[1] === this.version) return;

            var names = release.assets.map(function (asset) { return asset.name; });

            if (!this.offers(names, found[1])) return;

            this.rename(found[1]);
        }

        files() {
            return Array.from(this.root.querySelectorAll('a[href*="/releases/download/"]'));
        }

        offers(names, version) {
            return this.files().every(function (link) {
                var name = link.getAttribute('href').split('/').pop();

                return names.indexOf(this.swap(name, version)) !== -1;
            }, this);
        }

        swap(text, version) {
            return text.split(this.version).join(version);
        }

        rename(version) {
            this.root.querySelectorAll('a[href*="/releases/"]').forEach(function (link) {
                link.setAttribute('href', this.swap(link.getAttribute('href'), version));
            }, this);

            var texts = document.createTreeWalker(this.root, NodeFilter.SHOW_TEXT);

            while (texts.nextNode()) {
                texts.currentNode.data = this.swap(texts.currentNode.data, version);
            }

            this.root.setAttribute('data-version', version);
        }
    }

    document.querySelectorAll('[data-release]').forEach(function (root) {
        new ReleaseLinks(root).start();
    });
}());
