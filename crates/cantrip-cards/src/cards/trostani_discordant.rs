use cantrip_api::*;
use cantrip_mechanics::{effects, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "When Trostani enters, create two 1/1 white Soldier creature tokens with lifelink" (CR 111.1): both at once, under the
/// controller of the resolving ability.
fn create_two_soldiers_with_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER_LIFELINK, 2).map(drop)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_you_control,
        statics::plus_pt::<1, 1>,
        "Other creatures you control get +1/+1.",
    )],
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_two_soldiers_with_lifelink,
            "When Trostani enters, create two 1/1 white Soldier creature tokens with lifelink.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            effects::each_player_gains_control_of_the_creatures_they_own,
            "At the beginning of your end step, each player gains control of all creatures they own.",
        ),
    ],
    ..oracle::TROSTANI_DISCORDANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_LIFELINK];
