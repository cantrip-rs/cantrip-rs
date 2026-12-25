use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever Tori D'Avenant attacks, all other attacking creatures you control get +1/+1 until end of turn. Other red attacking
/// creatures you control gain trample until end of turn. Untap each other white attacking creature you control." (CR 508.1, 611.2c,
/// 701.26b): the three sets are fixed as the ability resolves, colours read then, and Tori herself is in none of them.
fn tori_attacks(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let others: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| id != item.object && g.is_attacking(id)).collect();
    let red_word = g.words(item.object).color(Color::Red);
    let white_word = g.words(item.object).color(Color::White);
    let red: Vec<ObjectId> = others.iter().copied().filter(|&id| g.chars(id).colors.has(red_word)).collect();
    let white: Vec<ObjectId> = others.iter().copied().filter(|&id| g.chars(id).colors.has(white_word)).collect();
    effects::pump_creatures_where(g, item.object, |_, id| others.contains(&id), 1, 1);
    g.end_sentence();
    instruction(g, |g| {
        for creature in red {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Trample);
        }
    });
    g.end_sentence();
    g.untap_together(&white);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        tori_attacks,
        "Whenever Tori D'Avenant attacks, all other attacking creatures you control get +1/+1 until end of turn. Other red attacking creatures you control gain trample until end of turn. Untap each other white attacking creature you control.",
    )],
    ..oracle::TORI_DAVENANT_FURY_RIDER
};
