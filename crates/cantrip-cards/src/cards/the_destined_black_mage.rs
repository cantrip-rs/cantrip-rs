use cantrip_api::*;
use cantrip_mechanics::{effects, party, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell, The Destined Black Mage deals 1 damage to each opponent. If you have a full party, it
/// deals 3 damage to each opponent instead" (CR 603.2, 700.8c): the party is read as the ability resolves (CR 608.2h), and the
/// damage is dealt by the Mage to every opponent together (CR 120.3, 120.2).
fn damage_each_opponent_by_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = if party::full(g, item.controller) { 3 } else { 1 };
    effects::damage_each_opponent(g, item, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{B}, {T}: Another target creature you control gains deathtouch until end of turn" (CR 602.2, 611.2a, 702.2b).
        ability(
            cost("{B}, {T}"),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>,
            "{B}, {T}: Another target creature you control gains deathtouch until end of turn.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            damage_each_opponent_by_party,
            "Whenever you cast a noncreature spell, The Destined Black Mage deals 1 damage to each opponent. If you have a full party, it deals 3 damage to each opponent instead.",
        ),
    ],
    ..oracle::THE_DESTINED_BLACK_MAGE
};
