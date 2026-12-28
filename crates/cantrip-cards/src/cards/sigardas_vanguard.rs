use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, triggers};
use cantrip_oracle as oracle;

/// Flash and flying are core keywords. "Choose any number of creatures with different powers. Those creatures gain double
/// strike until end of turn." (CR 608.2c, 702.4): chosen as the ability resolves, not targeted, among all creatures
/// whoever controls them (the rulings); the chosen list is kept, so a later change of power takes nothing away.
fn double_strike_to_chosen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let eligible = effects::creatures_on_the_battlefield(g);
    let rule = select::Selection::new(select::ANY_NUMBER).with(select::DIFFERENT_POWERS);
    let chosen = choose::select(g, item.controller, item.object, Purpose::Choose, eligible, rule)?;
    instruction(g, |g| {
        for creature in chosen {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::DoubleStrike);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        double_strike_to_chosen,
        "Whenever this creature enters or attacks, choose any number of creatures with different powers. Those creatures gain double strike until end of turn.",
    )],
    ..oracle::SIGARDAS_VANGUARD
};
