use cantrip_api::*;
use cantrip_mechanics::{partner_with, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Soldier creature token with lifelink." (CR 111.1): one token, under the controller of the trigger, which is
/// Merry's controller (CR 603.2c: "one or more" artifacts entering is one event, so one token however many enter at once).
fn make_lifelink_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SOLDIER_LIFELINK, 1)?;
    Ok(())
}

/// "A 1/1 white Soldier creature token with lifelink" (CR 111.4, 702.15).
static SOLDIER_LIFELINK: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Lifelink]),
    ..token!(Soldier)
};

pub static EXTRA: &[&CardDef] = &[&SOLDIER_LIFELINK];

/// "Whenever one or more artifacts you control enter, create a 1/1 white Soldier creature token with lifelink. This ability triggers
/// only once each turn." (CR 603.2c, 603.6a): the trigger fires on the batch of artifacts entering together, and the once-per-turn
/// limit is kept as `triggers_each_turn(1)` with the batch grouped by `once_per_batch` (as Elvish Archivist does).
pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Pippin, Warden of Isengard",
            "Partner with Pippin, Warden of Isengard (When this creature enters, target player may put Pippin into their hand from their library, then shuffle.)"
        ),
        triggered(
            triggers::ARTIFACT_YOU_CONTROL_ENTERS,
            make_lifelink_soldier,
            "Whenever one or more artifacts you control enter, create a 1/1 white Soldier creature token with lifelink. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1)
        .once_per_batch(),
    ],
    ..oracle::MERRY_WARDEN_OF_ISENGARD
};
