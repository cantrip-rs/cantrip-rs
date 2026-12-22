use cantrip_api::*;
use cantrip_mechanics::{bushido, replacements};
use cantrip_oracle as oracle;

/// "If a permanent would be put into a graveyard" (CR 110.1, 614.1a): from the battlefield, a token too, whoever's it is.
fn a_permanent_would_be_put_into_a_graveyard(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.from.is(ZoneKind::Battlefield) && z.to.is(ZoneKind::Graveyard))
}

pub static CARD: CardDef = CardDef {
    abilities: &[bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)")],
    replacements: &[replacement(ReplacementKind::ZoneChange, a_permanent_would_be_put_into_a_graveyard, replacements::exile_instead_apply,
        "exiles a permanent a graveyard would receive")],
    ..oracle::SAMURAI_OF_THE_PALE_CURTAIN
};
