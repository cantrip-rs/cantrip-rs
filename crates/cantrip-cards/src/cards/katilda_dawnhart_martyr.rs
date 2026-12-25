use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, lands, protection, targets};
use cantrip_oracle as oracle;

const VAMPIRE: u16 = lands::sub(Subtype::Vampire);

/// "The number of permanents you control that are Spirits and/or enchantments" (CR 109.2, 613.4): any permanent, one that is
/// both counted once, `source` itself among them. The Spirit word is one of its own text (CR 612).
fn spirits_and_enchantments_you_control(q: &dyn LayerQuery, source: ObjectId) -> i32 {
    let spirit = q.words(source).subtype(Subtype::Spirit);
    lands::count_you_control(q, source, &|c| c.has_subtype(spirit) || c.is(CardType::Enchantment))
}

/// "Katilda's power and toughness are each equal to [that number]" (CR 604.3, 613.4a): characteristic-defining, so in every zone.
fn power_and_toughness_are_spirits_and_enchantments(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = spirits_and_enchantments_you_control(q, source);
    chars.power = Some(n);
    chars.toughness = Some(n);
}

/// "Enchanted creature has flying, lifelink, and protection from Vampires" (CR 613.1f, 702.16a): the type is a word of the
/// Aura's text.
fn has_flying_lifelink_and_protection(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Flying).with(Keyword::Lifelink);
    protection::from_subtype_apply::<VAMPIRE>(q, source, chars);
}

/// "It gets +X/+X" (CR 613.4c), counted afresh for the Aura's controller, the Aura itself an enchantment among them.
fn gets_plus_x(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let x = spirits_and_enchantments_you_control(q, source);
    chars.power = chars.power.map(|v| v + x);
    chars.toughness = chars.toughness.map(|v| v + x);
}

/// The one sentence of the Aura, of which layer 6 has the first half and layer 7c the second.
const RISING_DAWN: &str = "Enchanted creature has flying, lifelink, and protection from Vampires, and it gets +X/+X, where X is the number of permanents you control that are Spirits and/or enchantments.";

pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, has_flying_lifelink_and_protection, RISING_DAWN),
        static_ability(Layer::PtModify, attached_object, gets_plus_x, RISING_DAWN),
    ],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::KATILDAS_RISING_DAWN
};

pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from_subtype::<VAMPIRE>("Protection from Vampires"),
        characteristic_defining(
            Layer::PtDefine,
            power_and_toughness_are_spirits_and_enchantments,
            "Katilda's power and toughness are each equal to the number of permanents you control that are Spirits and/or enchantments.",
        )
        .lost_pt(0, 0),
    ],
    ways: &[disturb::way(cost("{3}{W}{W}"), "Disturb {3}{W}{W}")],
    back: Some(&BACK),
    ..oracle::KATILDA_DAWNHART_MARTYR
};
