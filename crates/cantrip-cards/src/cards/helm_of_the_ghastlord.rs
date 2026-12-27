use cantrip_api::*;
use cantrip_mechanics::attach;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

const BLUE: u8 = Color::Blue as u8;
const BLACK: u8 = Color::Black as u8;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    // The granted abilities are the creature's own (CR 613.1f, 603.3a, 109.5): "an opponent" is an opponent of its controller (the rulings),
    // and "draw a card" is its controller's.
    delayed: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
            |g, item| effects::draw(g, item, 1),
            "Whenever this creature deals damage to an opponent, draw a card.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
            effects::that_player_discards_a_card,
            "Whenever this creature deals damage to an opponent, that player discards a card.",
        ),
    ],
    statics: &[
        static_ability(
            Layer::Ability,
            attach::attached_creature_of_color::<BLUE>,
            statics::has_delayed_ability::<0>,
            "As long as enchanted creature is blue, it gets +1/+1 and has \"Whenever this creature deals damage to an opponent, draw a card.\"",
        ),
        static_ability(
            Layer::PtModify,
            attach::attached_creature_of_color::<BLUE>,
            statics::plus_pt::<1, 1>,
            "As long as enchanted creature is blue, it gets +1/+1 and has \"Whenever this creature deals damage to an opponent, draw a card.\"",
        )
        .continues(),
        static_ability(
            Layer::Ability,
            attach::attached_creature_of_color::<BLACK>,
            statics::has_delayed_ability::<1>,
            "As long as enchanted creature is black, it gets +1/+1 and has \"Whenever this creature deals damage to an opponent, that player discards a card.\"",
        ),
        static_ability(
            Layer::PtModify,
            attach::attached_creature_of_color::<BLACK>,
            statics::plus_pt::<1, 1>,
            "As long as enchanted creature is black, it gets +1/+1 and has \"Whenever this creature deals damage to an opponent, that player discards a card.\"",
        )
        .continues(),
    ],
    ..oracle::HELM_OF_THE_GHASTLORD
};
