use cantrip_api::*;
use cantrip_mechanics::{attach, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +1/+1 and has first strike." (CR 604.1).
fn enchanted_creature_gets_1_1_apply_1(
    _: &dyn LayerQuery,
    _: ObjectId,
    chars: &mut Chars,
) {
    chars.keywords = chars.keywords.with(Keyword::FirstStrike);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_a_vigilant_warrior,
            "When this Aura enters, create a 1/1 white Warrior creature token with vigilance.",
        ),
    ],
    statics: &[
        static_ability(
            Layer::Ability,
            attach::attached_object,
            enchanted_creature_gets_1_1_apply_1,
            "Enchanted creature gets +1/+1 and has first strike.",
        ),
        static_ability(
                Layer::PtModify,
                attach::attached_object,
                cantrip_mechanics::statics::plus_pt::<1, 1>,
                "Enchanted creature gets +1/+1 and has first strike.",
            )
            .continues(),
    ],
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    ..oracle::CARTOUCHE_OF_SOLIDARITY
};

pub static EXTRA: &[&CardDef] = &[&tokens::WARRIOR_1_1_WHITE];
