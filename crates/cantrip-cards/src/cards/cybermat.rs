use cantrip_api::*;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

/// "It gets +X/+0 until end of turn, where X is the number of attacking artifact creatures" (CR 608.2h, 611.2a): counted as the ability
/// resolves, Cybermat itself among them. Only creatures attack (CR 508.1a), so an attacking artifact is an artifact creature.
fn gets_x_0(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.state().battlefield().iter().filter(|&&id| g.is_attacking(id) && g.chars(id).is(CardType::Artifact)).count() as i32;
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
        gets_x_0,
        "Whenever this creature attacks and isn't blocked, it gets +X/+0 until end of turn, where X is the number of attacking artifact creatures.",
    )],
    ..oracle::CYBERMAT
};
