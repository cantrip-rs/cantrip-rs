use cantrip_api::*;
use cantrip_mechanics::{chosen_to_sacrifice, grant_flashback, prevention, replacements, targets};
use cantrip_oracle as oracle;

/// "If damage would be dealt to Dralnu" (CR 614.1a): damage of any kind from any source, of more than none.
fn damage_to_this(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.amount > 0 && d.target == Target::Object(asker.source))
}

/// "... sacrifice that many permanents" (CR 701.21a): of Dralnu's controller's choice, Dralnu itself among those they may choose, and
/// every one of them where the damage was more than they are (the rulings). Damage from several sources at one time is one event,
/// and what it asks for is sacrificed together, at the time that damage is dealt: a sacrificed permanent's own abilities don't
/// trigger on it (the ruling).
fn sacrifice_that_many(g: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let player = asker.controller;
    let permanents = g.permanents_of(player);
    let chosen = chosen_to_sacrifice(g, player, asker.source, prevention::that_much(damage), permanents).unwrap_or_default();
    chosen.into_iter().map(|permanent| Together::Sacrifice { player, permanent }).collect()
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        damage_to_this,
        replacements::damage_is_not_dealt,
        "sacrifice that many permanents instead of damage to Dralnu",
    )
    .then(sacrifice_that_many)],
    abilities: &[ability(
        TAP,
        grant_flashback,
        "{T}: Target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost. (You may cast that card from your graveyard for its flashback cost. Then exile it.)",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    ..oracle::DRALNU_LICH_LORD
};
