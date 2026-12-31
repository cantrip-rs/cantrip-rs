use cantrip_api::*;
use cantrip_mechanics::replacements::{exile_instead_apply, opponents_nontoken_creature_would_die};
use cantrip_oracle as oracle;

/// "... exile that card with an ice counter on it instead" (CR 614.1a, 122.1): the counter is put on as the card is exiled, so it is
/// there with whatever else the card is exiled with.
fn exile_with_an_ice_counter(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    exile_instead_apply(q, asker, proposal);
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::Ice as usize] += 1;
    }
}

/// "Cards in exile your opponents own with ice counters on them" (CR 108.3): whoever controlled the creature and whatever put the
/// counter there, another Draugr Necromancer or this one before it left and came back (the rulings). Only cast, so not a land.
fn allows(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    let card = q.obj(card);
    player == asker.controller && card.owner != player && card.counters(CounterKind::Ice) > 0
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        opponents_nontoken_creature_would_die,
        exile_with_an_ice_counter,
        "exiles a nontoken creature an opponent controls with an ice counter on it instead of letting it die",
    )],
    // "... and you may spend mana from snow sources as though it were mana of any color to cast those spells" (CR 609.4b, 107.4h).
    exile_casts: &[ExileCast {
        text: "Cast with an ice counter, with snow mana as though of any color",
        from: ZoneKind::Exile,
        allows,
        additional: Cost::NONE,
        any_type: false,
        any_color: false,
        snow_as_any_color: true,
        lands: false,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::DRAUGR_NECROMANCER
};
