use cantrip_api::*;
use cantrip_oracle as oracle;

/// "White creatures and blue creatures can't block." (CR 509.1b): a creature that is either color, whoever controls it, may not
/// block; one that is both is one of them. The colors are those the enchantment's own text names now (CR 612.1).
fn white_and_blue_creatures_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    let words = q.words(source);
    !q.chars(blocker).colors.intersects(ColorSet::of(words.color(Color::White)).with(words.color(Color::Blue)))
}

pub static CARD: CardDef = CardDef { block_rules: &[white_and_blue_creatures_cant_block], ..oracle::MAGISTRATES_VETO };
