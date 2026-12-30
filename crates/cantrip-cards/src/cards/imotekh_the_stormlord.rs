use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more artifact cards leave your graveyard" (CR 603.10a): cards that were artifacts there, whatever they become.
fn artifact_card_leaves_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::cards_leave_your_graveyard(q, me, event)?;
    q.chars(fired.subject.object()?).is(CardType::Artifact).then_some(fired)
}

/// "Another target artifact creature you control" (CR 115.1, 109.5): both types, as it is now, and not Imotekh.
fn another_artifact_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::other_creature_you_control_filter(q, asker, t) && (targets::ARTIFACT_CREATURE.filter)(q, asker, t)
}

/// "Create two 2/2 black Necron Warrior artifact creature tokens" (CR 111.1), together.
fn create_two_necron_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::NECRON_WARRIOR, 2)?;
    Ok(())
}

/// "Another target artifact creature you control gets +2/+2 and gains menace until end of turn" (CR 611.2a, 702.111).
fn it_gets_plus_two_and_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_and_gains(g, item, 2, 2, Keyword::Menace)
}

/// "Whenever one or more artifact cards leave your graveyard": one trigger for the cards that leave together (CR 603.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, artifact_card_leaves_your_graveyard),
            create_two_necron_warriors,
            "Phaeron — Whenever one or more artifact cards leave your graveyard, create two 2/2 black Necron Warrior artifact creature tokens.",
        )
        .once_per_batch(),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            it_gets_plus_two_and_menace,
            "Grand Strategist — At the beginning of combat on your turn, another target artifact creature you control gets +2/+2 and gains menace until end of turn.",
        )
        .targets(&[target(another_artifact_creature_you_control)]),
    ],
    ..oracle::IMOTEKH_THE_STORMLORD
};

pub static EXTRA: &[&CardDef] = &[&tokens::NECRON_WARRIOR];
