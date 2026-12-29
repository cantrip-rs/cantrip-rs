use cantrip_api::*;
use cantrip_mechanics::{combat, draw_then_discard_two_unless_discarding, lands, library, select, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create X 2/2 white and blue Knight creature tokens with vigilance" (CR 111.1, 107.3m): the X the Siege was cast with,
/// which the permanent keeps.
fn x_knights(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x as u32;
    tokens::create(g, item.controller, &tokens::KNIGHT_WHITE_BLUE, x)?;
    Ok(())
}

/// +1: "Draw two cards. Then discard two cards unless you discard a creature card." (CR 608.2d): one creature card, or two
/// cards of any kind.
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    draw_then_discard_two_unless_discarding(g, item, 2, |chars| chars.is(CardType::Creature))
}

/// "Knights you control" (CR 109.2, 205.3m), from the command zone (CR 114.4): permanents with the subtype, a kindred one too. Knight
/// is a word of the emblem's text, which is the text of the ability that made it (CR 612.1).
const KNIGHTS_YOU_CONTROL: StaticAffects = statics::your_of_subtype::<{ lands::sub(Subtype::Knight) }>;

/// −2's emblem: "Knights you control get +1/+0 and have ward {1}." (CR 114.1, 702.21a)
pub static EMBLEM: CardDef = CardDef {
    name: "Teferi Akosa of Zhalfir emblem",
    has_cost: false,
    delayed: &[triggers::ward::<1>("Ward {1} (Whenever this permanent becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)")],
    statics: &[
        static_ability(Layer::Ability, KNIGHTS_YOU_CONTROL, statics::grant_delayed_ability, "Knights you control get +1/+0 and have ward {1}."),
        static_ability(Layer::PtModify, KNIGHTS_YOU_CONTROL, statics::plus_pt::<1, 0>, "Knights you control get +1/+0 and have ward {1}.").continues(),
    ],
    text: "Knights you control get +1/+0 and have ward {1}.",
    ..CardDef::BLANK
};

/// −3: "Tap any number of untapped creatures you control. When you do, ..." (CR 701.26a, 603.12): chosen as the ability
/// resolves, summoning-sick ones too; the reflexive ability triggers with the number tapped, none being a number too.
fn minus_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped = combat::tap_any_number_you_control(g, item, targets::filters::creature)?;
    g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(g.card_id(&BACK), 0), Target::None, tapped);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), plus_one, "+1: Draw two cards. Then discard two cards unless you discard a creature card."),
        ability(loyalty(-2), |g, item| { tokens::create_emblem(g, item.controller, &EMBLEM); Ok(()) }, "−2: You get an emblem with \"Knights you control get +1/+0 and have ward {1}.\""),
        ability(
            loyalty(-3),
            minus_three,
            "−3: Tap any number of untapped creatures you control. When you do, shuffle target nonland permanent an opponent controls with mana value X or less into its owner's library, where X is the number of creatures tapped this way.",
        ),
    ],
    // One target, so its own mana value is the total held to X, the number tapped.
    delayed: &[delayed_trigger(
        library::shuffle_first_target_in,
        "When you do, shuffle target nonland permanent an opponent controls with mana value X or less into its owner's library, where X is the number of creatures tapped this way.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS.together(select::total_mana_value_at_most(TargetSpec::COUNTED))])],
    // What +1 asks with.
    labels: &["Discard a creature card", "Discard two cards"],
    ..oracle::TEFERI_AKOSA_OF_ZHALFIR
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        x_knights,
        "When this Siege enters, create X 2/2 white and blue Knight creature tokens with vigilance.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_NEW_PHYREXIA
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT_WHITE_BLUE, &EMBLEM];
