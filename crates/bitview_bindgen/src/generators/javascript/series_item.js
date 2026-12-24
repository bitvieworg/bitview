/**
 * An item of a bulk answer. One the server couldn't give holds its `error`, and throws it when its data is read in any way.
 * @param {any} raw
 * @returns {AnySeriesData}
 */
function _wrapSeriesItem(raw) {
  const { error } = raw;
  if (!error) return _wrapSeriesData(raw);
  const get = () => {
    throw new BitviewError(error.message, undefined, error.code);
  };
  const item = { ...raw };
  for (const key of Reflect.ownKeys(_wrapSeriesData(/** @type {any} */ ({ version: 0, index: '', type: '', start: 0, end: 0, data: [] })))) Object.defineProperty(item, key, { get });
  return item;
}

