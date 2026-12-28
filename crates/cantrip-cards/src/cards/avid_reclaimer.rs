use cantrip_api::*;
use cantrip_oracle as oracle;

/// "If you control a Nissa planeswalker" (CR 205.3j): a permanent its controller controls that is a planeswalker and has the
/// planeswalker type Nissa, not one that is only named for her.
fn you_control_a_nissa_planeswalker(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let chars = q.chars(id);
        chars.is(CardType::Planeswalker) && chars.has_subtype(Subtype::Nissa)
    })
}

/// "{T}: Add {G} or {U}. If you control a Nissa planeswalker, you gain 2 life." (CR 605.1a, 605.3b): the controller chooses the
/// colour, the mana is added, then the life is gained if the condition holds; a mana ability that does not use the stack.
fn add_chosen_color_and_gain_two_if_nissa(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    if let Some(c) = color {
        g.add_mana(asker.controller, c.mana(), 1);
    }
    if you_control_a_nissa_planeswalker(g, asker) {
        g.gain_life(asker.controller, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_one_of(&[Color::Green, Color::Blue]).by(add_chosen_color_and_gain_two_if_nissa),
        "{T}: Add {G} or {U}. If you control a Nissa planeswalker, you gain 2 life.",
    )],
    ..oracle::AVID_RECLAIMER
};
