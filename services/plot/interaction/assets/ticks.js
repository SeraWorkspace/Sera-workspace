(function (win) {
  var ROUND = [1, 2, 2.5, 5, 10];
  var NEAR = 1e-9;
  var FINEST = 6;

  function rounded(low, high, rows) {
    var rough = (high - low) / rows;
    var power = Math.pow(10, Math.floor(Math.log(rough) / Math.LN10));
    var step = ROUND.map(function (by) { return by * power; }).filter(function (by) {
      return by >= rough * 0.999;
    })[0];
    var found = [];

    for (var i = Math.ceil(low / step - NEAR); i * step <= high + step * NEAR; i++) {
      found.push(i * step);
    }

    return found;
  }

  function digits(step) {
    var exact = 0;

    while (exact < FINEST && Math.abs(step * Math.pow(10, exact) % 1) > 1e-6
      && Math.abs(step * Math.pow(10, exact) % 1) < 1 - 1e-6) exact += 1;

    return exact;
  }

  win.__spTicks = { rounded: rounded, digits: digits };
})(window);
