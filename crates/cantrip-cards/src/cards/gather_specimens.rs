use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If a creature would enter the battlefield under an opponent's control": judged as it would exist there (CR 614.12), a token or not.
fn a_creature_enters_under_an_opponent(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.to.is(ZoneKind::Battlefield) && z.controller != asker.controller && q.chars(z.object).is(CardType::Creature))
}

fn it_enters_under_your_control(_: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    let Proposal::ZoneChange(z) = proposal else { return };
    z.controller = asker.controller;
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], replacements::make_replacement_this_turn),
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        a_creature_enters_under_an_opponent,
        it_enters_under_your_control,
        "it enters under your control instead",
    )
    .of_whose_control()
    .text("If a creature would enter the battlefield under an opponent's control this turn, it enters under your control instead.")],
    ..oracle::GATHER_SPECIMENS
};
