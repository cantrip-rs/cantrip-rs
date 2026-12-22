use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// The white Spirit Cleric creature token it makes (CR 111.4): "This token's power and toughness are each equal to the number of
/// Spirits you control" (CR 604.3, 613.4a), counted as the layers are applied, the token itself among them.
pub static SPIRIT_CLERIC: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_subtype_you_control::<{ lands::sub(Subtype::Spirit) }>,
        "This token's power and toughness are each equal to the number of Spirits you control.",
    )
    .lost_pt(0, 0)],
    ..token!(Spirit Cleric)
};

/// "As long as you control seven or more enchantments" (CR 604.2): the enchantments its controller controls, this one among
/// them, as the layers have left them.
fn seven_or_more_enchantments_you_control(view: &dyn LayerQuery, source: ObjectId) -> bool {
    lands::count_you_control(view, source, &|c| c.is(CardType::Enchantment)) >= 7
}

/// "As long as you control seven or more enchantments, creatures you control have flying and vigilance" (CR 613.1f, 613.6): the
/// creatures this card's controller controls, while the condition holds.
fn creatures_you_control_while_seven_enchantments(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(view, source, affected, so_far) && seven_or_more_enchantments_you_control(view, source)
}

/// "Whenever you cast an enchantment spell, create a white Spirit Cleric creature token ..." (CR 603.2, 111.2): the token goes under
/// the ability's controller, one per trigger.
fn create_spirit_cleric(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SPIRIT_CLERIC, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_an_enchantment),
        create_spirit_cleric,
        "Whenever you cast an enchantment spell, create a white Spirit Cleric creature token with \"This token's power and toughness are each equal to the number of Spirits you control.\"",
    )],
    statics: &[static_ability(
        Layer::Ability,
        creatures_you_control_while_seven_enchantments,
        statics::have_flying_and_vigilance,
        "As long as you control seven or more enchantments, creatures you control have flying and vigilance.",
    )],
    ..oracle::HALLOWED_HAUNTING
};

pub static EXTRA: &[&CardDef] = &[&SPIRIT_CLERIC];
