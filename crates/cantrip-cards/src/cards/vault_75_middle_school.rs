use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// I: "Exile all creatures with power 4 or greater." (CR 406.2, 101.4): every creature, whoever controls it, with that power as the
/// chapter resolves, all at once.
fn exile_the_big_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let big: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).power.is_some_and(|p| p >= 4)).collect();
    g.exile_all(&big);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, exile_the_big_creatures, "I \u{2014} Exile all creatures with power 4 or greater."),
        chapter(2, effects::plus_one_counter_on_each_creature_you_control, "II \u{2014} Put a +1/+1 counter on each creature you control."),
        chapter(3, effects::plus_one_counter_on_each_creature_you_control, "III \u{2014} Put a +1/+1 counter on each creature you control."),
    ],
    ..oracle::VAULT_75_MIDDLE_SCHOOL
};
