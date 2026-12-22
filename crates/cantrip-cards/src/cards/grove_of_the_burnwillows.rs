use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Add {R} or {G}. Each opponent gains 1 life." (CR 605.1a, 119.3): the color named as the ability was activated, then the life.
fn add_chosen_and_each_opponent_gains_one(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    g.add_mana(asker.controller, color.mana(), 1);
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().opponents(asker.controller).collect();
    for opponent in opponents {
        g.gain_life(opponent, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP, add_one_of(&[Color::Red, Color::Green]).by(add_chosen_and_each_opponent_gains_one), "{T}: Add {R} or {G}. Each opponent gains 1 life."),
    ],
    ..oracle::GROVE_OF_THE_BURNWILLOWS
};
