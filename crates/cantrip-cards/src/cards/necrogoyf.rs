use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, triggers};
use cantrip_oracle as oracle;

/// "Necrogoyf's power is equal to the number of creature cards in all graveyards" (CR 604.3): as Lhurgoyf's, counted in the
/// layers before this one (`creature_cards_in_graveyards_in_layers`). Its toughness is the printed 4.
fn power_is_creature_cards_in_all_graveyards(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let count = graveyards::creature_cards_in_graveyards_in_layers(q).count();
    chars.power = Some(count as i32);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_creature_cards_in_all_graveyards,
        "Necrogoyf's power is equal to the number of creature cards in all graveyards.",
    )
    .lost_pt(0, 4)],
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        effects::that_player_discards_a_card,
        "At the beginning of each player's upkeep, that player discards a card.",
    )],
    madness: Some(mana("{1}{B}{B}")),
    ..oracle::NECROGOYF
};
