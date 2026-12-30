use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Black creatures can't block." (CR 509.1b): no creature that is black as blockers are declared blocks anything, whoever
/// controls it, this one included. The color is read through the words of this card's text (CR 612.2).
fn black_creatures_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    !q.chars(blocker).colors.has(q.words(source).color(Color::Black))
}

pub static CARD: CardDef = CardDef { block_rules: &[black_creatures_cant_block], ..oracle::RAZORJAW_ONI };
