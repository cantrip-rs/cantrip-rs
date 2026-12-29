use cantrip_api::*;
use cantrip_mechanics::{choose, tokens};
use cantrip_oracle as oracle;

/// "Create three 1/1 colorless Servo artifact creature tokens. You may cast a spell with mana value 3 or less from your
/// hand without paying its mana cost." (CR 111.1, 608.2c): the tokens first, all at once; then the free cast, made during
/// the resolution with its timing waived (CR 118.9a, 608.2g) and judged by the spell's mana value (CR 202.3).
fn expertise(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SERVO, 3)?;
    g.end_sentence();
    choose::may_cast_from_hand_free(g, item.controller, item.object, "", |_, _, way| way.mana_value <= 3)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], expertise), ..oracle::SRAMS_EXPERTISE };

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];
