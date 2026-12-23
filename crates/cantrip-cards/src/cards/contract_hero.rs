use cantrip_api::*;
use cantrip_mechanics::{effects, pump, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "You may sacrifice an artifact or discard a card. If you do, this creature gets +2/+0 until end of turn" (CR 608.2d): the
/// player chooses which of the two to do, or to do neither, as the ability resolves.
fn sacrifice_an_artifact_or_discard_for_plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_sacrifice_or_discard(g, item.controller, item.object, CardType::Artifact, select::CARD)? {
        pump(g, item.object, item.object, 2, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_a_treasure, "When this creature enters, create a Treasure token."),
        triggered(
            triggers::THIS_ATTACKS,
            sacrifice_an_artifact_or_discard_for_plus_two,
            "Whenever this creature attacks, you may sacrifice an artifact or discard a card. If you do, this creature gets +2/+0 until end of turn.",
        ),
    ],
    labels: &["Sacrifice an artifact", "Discard a card", "Neither"],
    ..oracle::CONTRACT_HERO
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
