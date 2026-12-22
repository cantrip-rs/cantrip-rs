use cantrip_api::*;
use cantrip_mechanics::{effects, reconfigure, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_OR_EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            |g, item| effects::draw(g, item, 1),
            "Whenever this creature or equipped creature deals combat damage to a player, draw a card.",
        ),
        reconfigure::attach(mana("{2}"), "Reconfigure {2} ({2}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach(mana("{2}"), "Reconfigure {2} ({2}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    statics: &[reconfigure::NOT_A_CREATURE_WHILE_ATTACHED],
    reconfigure: true,
    ..oracle::ACQUISITION_OCTOPUS
};
