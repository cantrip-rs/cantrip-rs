use cantrip_api::*;
use cantrip_mechanics::devotion;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, it deals damage to each opponent equal to your devotion to red." The devotion is counted as the
/// ability resolves - red read through the words of this card's text - and this creature counts toward it while it is
/// on the battlefield (CR 700.5).
fn damage_each_opponent_devotion_to_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = g.words(item.object).color(Color::Red);
    let amount = devotion::devotion(g, item.controller, color);
    effects::damage_each_opponent(g, item, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        damage_each_opponent_devotion_to_red,
        "When this creature enters, it deals damage to each opponent equal to your devotion to red. (Each {R} in the mana costs of permanents you control counts toward your devotion to red.)",
    )],
    ..oracle::FANATIC_OF_MOGIS
};
