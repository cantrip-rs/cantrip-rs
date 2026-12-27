use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "{T}, Exile this artifact: Exile all graveyards."
fn exile_graveyards(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    effects::exile_all_graveyards(g);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::scry_one, "When this artifact enters, scry 1."),
        ability(TAP.and(EXILE_THIS), exile_graveyards, "{T}, Exile this artifact: Exile all graveyards."),
    ],
    ..oracle::SENTINEL_TOTEM
};
