use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, your life total can't change, and permanents you control gain hexproof and indestructible." One
/// sentence, so one instruction. The first part is a rule about the player (CR 119.7, 119.8, 611.2c): no permanent is named by
/// it. The second changes characteristics, so it is given to the permanents its controller has as the spell resolves, and to
/// none that comes later (CR 611.2c, 702.11, 702.12).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        g.add_player_effect(item.controller, item.object, EffectKind::LifeTotalCantChange(item.controller), Duration::EndOfTurn);
        effects::permanents_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Hexproof, Keyword::Indestructible]).0 }>(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[way(Cost::sacrifice(1, targets::filters::nontoken_creature_of_color::<{ cost_reduction::color(Color::White) }>), ZoneKind::Hand, "Sacrifice a nontoken white creature")],
    ..oracle::FLARE_OF_FORTITUDE
};
