use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, statics, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Lieutenant — As long as you control your commander, this creature gets +2/+2 and has ..." (CR 903.3d, 613.4c, 613.1f): this creature only.
fn itself_while_you_control_your_commander(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::itself(q, source, affected, so_far) && statics::you_control_your_commander_in_layers(q, source)
}

pub static CARD: CardDef = CardDef {
    // The ability the lieutenant's static grants (CR 603.2, 701.21a): the damaged player chooses among the creatures they control.
    delayed: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::that_player_sacrifices::<{ card_types(&[CardType::Creature]) }>,
        "Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice.",
    )],
    statics: &[
        static_ability(
            Layer::PtModify,
            itself_while_you_control_your_commander,
            statics::plus_pt::<2, 2>,
            "Lieutenant \u{2014} As long as you control your commander, this creature gets +2/+2.",
        ),
        static_ability(
            Layer::Ability,
            itself_while_you_control_your_commander,
            statics::grant_delayed_ability,
            "Lieutenant \u{2014} As long as you control your commander, this creature has \"Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice.\"",
        ),
    ],
    ..oracle::DEMON_OF_WAILING_AGONIES
};
