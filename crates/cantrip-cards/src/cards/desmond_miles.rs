use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "Desmond Miles gets +1/+0 for each other Assassin you control and each Assassin card in your graveyard." (CR 613.4c): the
/// permanents and the cards as the earlier layers made them, Assassin read through this card's words (CR 612).
fn plus_one_per_other_assassin_and_assassin_card(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::plus_per_other_subtype_you_control::<{ lands::sub(Subtype::Assassin) }, 1, 0>(q, source, chars);
    let assassin = q.words(source).subtype(Subtype::Assassin);
    let state = q.state();
    let cards = state.graveyard_cards(state.obj(source).controller).filter(|&card| q.chars(card).has_subtype(assassin)).count();
    chars.power = chars.power.map(|power| power + cards as i32);
}

/// "Surveil X, where X is the amount of damage it dealt to that player." (CR 701.25)
fn surveil_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, item.matched_damage_amount() as usize)
}

/// Menace is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_one_per_other_assassin_and_assassin_card,
        "Desmond Miles gets +1/+0 for each other Assassin you control and each Assassin card in your graveyard.",
    )],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        surveil_that_much,
        "Whenever Desmond Miles deals combat damage to a player, surveil X, where X is the amount of damage it dealt to that player.",
    )
    .damage_amount()],
    ..oracle::DESMOND_MILES
};
