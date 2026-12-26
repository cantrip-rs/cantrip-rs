use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "−5: Destroy all other permanents except for lands and tokens." (CR 701.8a, 101.4): every player's, at once; "other" leaves
/// Elspeth Tirel herself out. A land that is a creature is a land.
fn destroy_other_nonland_nontoken_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != item.object && !g.obj(id).token && !g.chars(id).is(CardType::Land))
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::gain_life_per_creature_you_control::<1>, "+2: You gain 1 life for each creature you control."),
        ability(loyalty(-2), tokens::create_soldiers::<3>, "\u{2212}2: Create three 1/1 white Soldier creature tokens."),
        ability(loyalty(-5), destroy_other_nonland_nontoken_permanents, "\u{2212}5: Destroy all other permanents except for lands and tokens."),
    ],
    ..oracle::ELSPETH_TIREL
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
