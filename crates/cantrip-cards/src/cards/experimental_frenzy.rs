use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "You can't ... cast spells from your hand." (CR 101.2, 601.3): the controller, whatever permission or cost they would cast it by.
/// Another ability of a card in the hand (cycling) is no spell and may still be activated.
fn you_cast_nothing_from_your_hand(_: &dyn Query, asker: &Asker, player: PlayerId, from: Zone) -> bool {
    player != asker.controller || !from.is(ZoneKind::Hand)
}

/// "You can't play lands ... from your hand." (CR 101.2, 305.1): the controller; a land card an effect puts onto the battlefield from
/// the hand is not played.
fn you_play_no_land_from_your_hand(q: &dyn Query, asker: &Asker, player: PlayerId, land: ObjectId, _: CardId) -> bool {
    player != asker.controller || !q.obj(land).zone.is(ZoneKind::Hand)
}

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopLands, PlayRule::LibraryTopSpells(targets::filters::any, None)],
    cast_rules: &[you_cast_nothing_from_your_hand],
    land_play_rules: &[you_play_no_land_from_your_hand],
    abilities: &[ability(cost("{3}{R}"), effects::destroy_this, "{3}{R}: Destroy this enchantment.")],
    ..oracle::EXPERIMENTAL_FRENZY
};
