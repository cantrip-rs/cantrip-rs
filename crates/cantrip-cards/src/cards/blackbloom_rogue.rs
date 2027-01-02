use cantrip_api::*;
use cantrip_mechanics::{mana, statics};
use cantrip_oracle as oracle;

/// "This creature gets +3/+0 as long as an opponent has eight or more cards in their graveyard." (CR 613.4c): any one opponent,
/// and once however many of them do (the ruling).
fn while_an_opponent_has_eight(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = q.state();
    statics::itself(q, source, affected, so_far) && state.opponents(state.obj(source).controller).any(|p| state.graveyard_cards(p).count() >= 8)
}

/// Blackbloom Bog: "This land enters tapped. {T}: Add {B}."
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::B), "{T}: Add {B}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::BLACKBLOOM_BOG
};

/// Menace is a core keyword.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        while_an_opponent_has_eight,
        statics::plus_pt::<3, 0>,
        "This creature gets +3/+0 as long as an opponent has eight or more cards in their graveyard.",
    )],
    back: Some(&BACK),
    ..oracle::BLACKBLOOM_ROGUE
};
