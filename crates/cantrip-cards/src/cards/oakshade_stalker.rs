use cantrip_api::*;
use cantrip_mechanics::flash_cost;
use cantrip_oracle as oracle;

/// "You may cast this spell as though it had flash if you pay {2} more to cast it" (CR 601.2b, 601.2f): the optional cost
/// `flash_cost` gives. Daybound comes from the JSON, and so does the nightbound back face, Moonlit Ambusher (a 6/3 with no
/// abilities): it has nothing to add here.
pub static CARD: CardDef = CardDef {
    optional_cost: Some(flash_cost::OPTIONAL_COST),
    labels: flash_cost::LABELS,
    ..oracle::OAKSHADE_STALKER
};
