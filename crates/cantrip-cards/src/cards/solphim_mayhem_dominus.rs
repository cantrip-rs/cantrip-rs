use cantrip_api::*;
use cantrip_mechanics::{effects, replacements};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "If a source you control would deal noncombat damage to an opponent or a permanent an opponent controls, it deals double
    // that damage to that player or permanent instead." (CR 614.1a, 120.3)
    replacements: &[replacement(
        ReplacementKind::Damage,
        replacements::noncombat_damage_you_deal_to_an_opponent_or_their_permanent,
        replacements::double_that_damage,
        "deals double that damage instead",
    )],
    abilities: &[ability(
        // The discard is a cost (CR 602.2b); the Phyrexian symbols are paid with {R} or 2 life each (CR 107.4f).
        cost("{1}{R/P}{R/P}").and(discard_cards(2)),
        // "Put an indestructible counter on Solphim." (CR 122.1b): nothing once it has left the battlefield (CR 400.7).
        effects::counters_on_self::<{ CounterKind::Indestructible as usize }, 1>,
        "{1}{R/P}{R/P}, Discard two cards: Put an indestructible counter on Solphim. ({R/P} can be paid with either {R} or 2 life.)",
    )],
    ..oracle::SOLPHIM_MAYHEM_DOMINUS
};
