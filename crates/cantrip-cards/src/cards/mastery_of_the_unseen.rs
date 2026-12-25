use cantrip_api::*;
use cantrip_mechanics::{effects, manifest, triggers};
use cantrip_oracle as oracle;

/// "You gain 1 life for each creature you control" (CR 119.3, 608.2h): counted as the ability resolves, one gain.
fn gain_a_life_for_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.controller(id) == item.controller).count();
    g.gain_life(item.controller, creatures as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::TURNED_FACE_UP, triggers::permanent_you_control_turned_face_up),
            gain_a_life_for_each_creature_you_control,
            "Whenever a permanent you control is turned face up, you gain 1 life for each creature you control.",
        ),
        ability(cost("{3}{W}"), manifest::controller_manifests, "{3}{W}: Manifest the top card of your library."),
    ],
    ..oracle::MASTERY_OF_THE_UNSEEN
};
