use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, library, statics, targets, tokens};
use cantrip_oracle as oracle;

/// "+1: Up to one target land you control becomes a 3/3 Elemental creature with vigilance, hexproof, and haste until your next turn. It's
/// still a land." (CR 205.1b, 611.2a, 613.1d, 613.1f, 613.4b): nothing with no land chosen, or none still legal (CR 608.2b). The creature
/// type is a word of this card's text (CR 612.2).
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let animation = Animation {
        power: 3,
        toughness: 3,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Vigilance, Keyword::Hexproof, Keyword::Haste]),
        ability: None,
    };
    animate(g, item.object, land, &animation, Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

fn minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_may_take_into_hand(g, item.controller, item.object, 3, "permanent", targets::is_permanent_card)?;
    Ok(())
}

/// "You may ... cast permanent spells from your graveyard" (CR 601.3, 110.4b): a permission for the face's own mana cost
/// (`GrantedWay::permission`), at the times the spell could be cast anyway (the ruling).
fn cast_permanent_spell_from_graveyard(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    let c = q.chars(card);
    (player == asker.controller && !c.is(CardType::Instant) && !c.is(CardType::Sorcery)).then(|| Cost::mana(q.card(c.card).cost))
}

pub static EMBLEM: CardDef = CardDef {
    name: "Wrenn and Realmbreaker emblem",
    has_cost: false,
    play_rules: &[PlayRule::LandsFromGraveyard],
    granted_ways: &[GrantedWay {
        text: "You may play lands and cast permanent spells from your graveyard.",
        cost: cast_permanent_spell_from_graveyard,
        permission: true,
        ..GrantedWay::CAST
    }],
    text: "You may play lands and cast permanent spells from your graveyard.",
    ..CardDef::BLANK
};

fn minus_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_lands,
        statics::grant_delayed_ability,
        "Lands you control have \"{T}: Add one mana of any color.\"",
    )],
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    abilities: &[
        ability(
            loyalty(1),
            plus_one,
            "+1: Up to one target land you control becomes a 3/3 Elemental creature with vigilance, hexproof, and haste until your next turn. It's still a land.",
        )
        .targets(&[targets::LAND_YOU_CONTROL.optional()]),
        ability(loyalty(-2), minus_two, "\u{2212}2: Mill three cards. You may put a permanent card from among the milled cards into your hand."),
        ability(loyalty(-7), minus_seven, "\u{2212}7: You get an emblem with \"You may play lands and cast permanent spells from your graveyard.\""),
    ],
    ..oracle::WRENN_AND_REALMBREAKER
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
