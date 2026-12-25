use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When Gadwick enters, draw X cards." (CR 107.3m, 603.6a): X is the one Gadwick was cast with, which the permanent keeps
/// as it enters; nothing is drawn when it entered without being cast with an X.
fn draw_x_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(g.obj(item.object).x);
    effects::draw(g, item, x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, draw_x_cards, "When Gadwick enters, draw X cards."),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Blue as u8 }>),
            effects::tap_targets,
            "Whenever you cast a blue spell, tap target nonland permanent an opponent controls.",
        )
        .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::GADWICK_THE_WIZENED
};
