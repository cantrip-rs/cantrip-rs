use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// Untap all creatures: every creature on the battlefield, all players'.
fn untap_all(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    g.untap_together(&creatures);
    Ok(())
}

/// "Creatures don't untap during their controllers' untap steps" (CR 502.3): every creature, whoever controls it, as the
/// untap step begins. A rule of the Alarm, never an ability of the creatures (CR 113.1a), so a creature that has lost its
/// abilities is still under it (CR 613.1f).
fn creatures_dont_untap(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::CREATURE_ENTERS, untap_all, "Whenever a creature enters, untap all creatures.")],
    untap_bans: &[creatures_dont_untap],
    ..oracle::INTRUDER_ALARM
};
