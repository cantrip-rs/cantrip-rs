use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_ATTACKS;
use cantrip_mechanics::{damage_target, fight, statics, targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever Duggan enters or attacks, investigate." (CR 701.16a): one Clue for its controller each time.
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

/// "Duggan deals damage equal to twice its power to another target creature." (CR 120.3, 608.2h): the power is read as this
/// resolves, or as Duggan last had it once he has left the battlefield (CR 113.7a), and a power of 0 or less deals none (CR 107.1b).
/// A target no longer legal is dealt nothing (CR 608.2b), as `damage_target` does.
fn twice_its_power_to_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = fight::damage_equal_to_power(g, item.object);
    damage_target(g, item, 0, 2 * power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS_OR_ATTACKS, investigate, "Whenever Duggan enters or attacks, investigate."),
        ability(cost("{1}{G}").and(TAP), twice_its_power_to_first_target, "The Most Important Punch in History — {1}{G}, {T}: Duggan deals damage equal to twice its power to another target creature. Activate only once.")
            .targets(&[targets::OTHER_CREATURE])
            .once(),
    ],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_and_toughness_are_cards_in_your_hand,
        "Duggan's power and toughness are each equal to the number of cards in your hand.",
    )
    .lost_pt(0, 0)],
    ..oracle::DUGGAN_PRIVATE_DETECTIVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
