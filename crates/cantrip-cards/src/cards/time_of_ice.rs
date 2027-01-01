use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// III: "Return all tapped creatures to their owners' hands." (CR 101.4, 608.2h): every creature tapped as this resolves,
/// whoever tapped it and whoever controls it, all at once.
fn return_all_tapped_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let tapped: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.obj(id).tapped).collect();
    g.return_to_hand(&tapped);
    Ok(())
}

const ONE_AND_TWO: &str = "I, II \u{2014} Tap target creature an opponent controls. It doesn't untap during its controller's untap step for as long as you control this Saga.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::tap_target_while_you_control_source, ONE_AND_TWO).targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        chapter(2, effects::tap_target_while_you_control_source, ONE_AND_TWO).targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        chapter(3, return_all_tapped_creatures, "III \u{2014} Return all tapped creatures to their owners' hands."),
    ],
    ..oracle::TIME_OF_ICE
};
