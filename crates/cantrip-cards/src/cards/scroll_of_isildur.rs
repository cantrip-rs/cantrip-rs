use cantrip_api::*;
use cantrip_mechanics::{effects, targets, the_ring};
use cantrip_oracle as oracle;

/// "Gain control of up to one target artifact for as long as you control this Saga. The Ring tempts you." (CR 611.2b, 701.54):
/// the control change lasts while the Saga stays under the controller's control; the Ring then tempts, even with no artifact taken.
fn chapter_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_control_of_target_while_you_control_source(g, item)?;
    g.end_sentence();
    the_ring::the_ring_tempts_you(g, item)
}

/// "Draw a card for each tapped creature target opponent controls." (CR 121.2, 608.2h): counted as the chapter resolves.
fn draw_for_tapped_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let tapped = g.permanents_of(opponent).into_iter().filter(|&id| g.obj(id).tapped && g.chars(id).is(CardType::Creature)).count();
    effects::draw(g, item, tapped as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            chapter_one,
            "I \u{2014} Gain control of up to one target artifact for as long as you control this Saga. The Ring tempts you.",
        )
        .targets(&[targets::ARTIFACT.optional()]),
        chapter(
            2,
            effects::tap_and_stun_each_target,
            "II \u{2014} Tap up to two target creatures. Put a stun counter on each of them.",
        )
        .targets(&[targets::CREATURE.between(0, 2)]),
        chapter(
            3,
            draw_for_tapped_creatures,
            "III \u{2014} Draw a card for each tapped creature target opponent controls.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::SCROLL_OF_ISILDUR
};
