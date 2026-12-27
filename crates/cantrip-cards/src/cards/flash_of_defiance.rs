use cantrip_api::*;
use cantrip_mechanics::{flashback, lasting_rules};
use cantrip_oracle as oracle;

/// "Green creatures and white creatures" (CR 105.2, 611.2c), asked as the rule is read: it changes no characteristics, so a creature
/// that enters or becomes green or white later is one too. The colours are read through this card's words (CR 612.2).
fn green_or_white_creatures(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    let (words, chars) = (q.words(asker.source), q.chars(id));
    chars.is(CardType::Creature) && (chars.colors.has(words.color(Color::Green)) || chars.colors.has(words.color(Color::White)))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], lasting_rules::lasting_rule_this_turn),
    lasting_rules: &[LastingRule {
        text: "Green creatures and white creatures can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: green_or_white_creatures,
    }],
    ways: &[flashback::way(cost("{1}{R}").and(life(3)), "Flashback\u{2014}{1}{R}, Pay 3 life.")],
    ..oracle::FLASH_OF_DEFIANCE
};
