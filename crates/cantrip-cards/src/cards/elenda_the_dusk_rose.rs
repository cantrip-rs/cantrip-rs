use cantrip_api::*;
use cantrip_mechanics::triggers::{ANOTHER_CREATURE_DIES, THIS_DIES};
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "When Elenda dies, create X 1/1 white Vampire creature tokens with lifelink, where X is Elenda's power." X is her power
/// as she last existed on the battlefield (CR 603.10a, 608.2h; the ruling): her +1/+1 counters and pumps included, never a
/// counter one of her own triggers would have put on her after she died. None for a power of 0 or less (CR 107.1b); the
/// tokens are made together, as one event.
fn create_vampires_for_her_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_equal_to_last_known_power(g, item, &tokens::VAMPIRE_LIFELINK, false)
}

/// "Whenever another creature dies" is any player's creature, and looks back in time, so it triggers for each creature that
/// dies with Elenda (CR 603.10a); its counter then goes nowhere, since she is a new object in the graveyard (CR 400.7; the
/// ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(ANOTHER_CREATURE_DIES, effects::plus_one_counter_on_this, "Whenever another creature dies, put a +1/+1 counter on Elenda."),
        triggered(
            THIS_DIES,
            create_vampires_for_her_power,
            "When Elenda dies, create X 1/1 white Vampire creature tokens with lifelink, where X is Elenda's power.",
        ),
    ],
    ..oracle::ELENDA_THE_DUSK_ROSE
};

pub static EXTRA: &[&CardDef] = &[&tokens::VAMPIRE_LIFELINK];
