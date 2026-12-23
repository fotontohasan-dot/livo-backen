// DB সারি থেকে শুধু নাম-বলা ঘরগুলো নেয়: rows.map(pickFields(['id', 'name']))
const pickFields = (fields) => (row) => (row
  ? Object.fromEntries(fields.filter((f) => row[f] !== undefined).map((f) => [f, row[f]]))
  : null);

module.exports = { pickFields };
