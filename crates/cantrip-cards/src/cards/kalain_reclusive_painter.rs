use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Other creatures you control enter with an additional +1/+1 counter on them for each mana from a Treasure spent to cast them" (CR
/// 614.1d, 614.12, 601.2h): a creature spell, judged as the creature it would be on the battlefield. Nothing was spent on one that is
/// not cast.
fn other_creatures_paid_with_treasures(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.controller == asker.controller
            && z.object != asker.source
            && q.chars(z.object).is(CardType::Creature)
            && q.history().mana_from_spent_to_cast(z.object, SourceKind::Treasure) > 0)
}

fn enters_with_a_counter_for_each(q: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += q.history().mana_from_spent_to_cast(z.object, SourceKind::Treasure) as i32;
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, tokens::create_a_treasure, "When Kalain enters, create a Treasure token.")],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        other_creatures_paid_with_treasures,
        enters_with_a_counter_for_each,
        "enters with an additional +1/+1 counter for each mana from a Treasure spent to cast it",
    )],
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::KALAIN_RECLUSIVE_PAINTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
