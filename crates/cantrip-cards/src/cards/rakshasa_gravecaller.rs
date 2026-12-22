use cantrip_api::*;
use cantrip_mechanics::{exploit, tokens};
use cantrip_oracle as oracle;

/// "Exploit" (CR 702.110): the keyword's sacrifice is the exploit event.
/// "When this creature exploits a creature, create two 2/2 black Zombie creature tokens."
pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            tokens::create_zombies::<2>,
            "When this creature exploits a creature, create two 2/2 black Zombie creature tokens.",
        ),
    ],
    ..oracle::RAKSHASA_GRAVECALLER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
