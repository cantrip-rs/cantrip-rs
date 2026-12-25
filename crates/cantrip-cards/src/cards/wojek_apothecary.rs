use cantrip_api::*;
use cantrip_mechanics::{prevention, radiance, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 1 damage that would be dealt to target creature and each other creature that shares a color with it this turn."
/// (CR 615.7): a shield of 1 on each of them.
fn prevent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = radiance::affected(g, item, CardType::Creature);
    instruction(g, |g| {
        for id in creatures {
            prevention::this_turn(g, item, Target::Object(id), 0, Shield::Next(1));
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        prevent,
        "Radiance \u{2014} {T}: Prevent the next 1 damage that would be dealt to target creature and each other creature that shares a color with it this turn.",
    )
    .targets(&[targets::CREATURE])],
    granted_preventions: &[prevention::ANY_DAMAGE.text(
        "Prevent the next 1 damage that would be dealt to target creature and each other creature that shares a color with it this turn.",
    )],
    ..oracle::WOJEK_APOTHECARY
};
