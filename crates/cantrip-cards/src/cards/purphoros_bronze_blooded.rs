use cantrip_api::*;
use cantrip_mechanics::{delayed, devotion, hand, statics};
use cantrip_oracle as oracle;

/// "You may put a red creature card or an artifact creature card from your hand onto the battlefield. Sacrifice it at the beginning
/// of the next end step." (CR 608.2d, 603.7): the color is read through the words of this ability's text (CR 612.2), and the
/// sacrifice is of the object put onto the battlefield alone.
fn put_red_or_artifact_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let red = g.words(item.object).color(Color::Red);
    let Some(entered) = hand::may_put_onto_battlefield(g, item.controller, item.object, |c| {
        c.is(CardType::Creature) && (c.colors.has(red) || c.is(CardType::Artifact))
    })? else {
        return Ok(());
    };
    if g.is_on_battlefield(entered) {
        delayed::at_next_end_step(g, item, 0, Target::Object(entered));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[
        devotion::not_a_creature_below::<{ 1 << Color::Red as u8 }, 5>("As long as your devotion to red is less than five, Purphoros isn't a creature."),
        static_ability(Layer::Ability, statics::other_creatures_you_control, statics::have_haste, "Other creatures you control have haste."),
    ],
    abilities: &[ability(
        cost("{2}{R}"),
        put_red_or_artifact_creature,
        "{2}{R}: You may put a red creature card or an artifact creature card from your hand onto the battlefield. Sacrifice it at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "Sacrifice it.")],
    ..oracle::PURPHOROS_BRONZE_BLOODED
};
