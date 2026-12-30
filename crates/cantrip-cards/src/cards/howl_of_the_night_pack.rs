use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 2/2 green Wolf creature token for each Forest you control." (CR 111.1, 608.2h, 205.3i, 612.2): the Forests you
/// control are counted once as the spell resolves, any land with the type, and the Wolves are made at once.
fn howl(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_x_where_x_is_the_number_you_control(g, item, &tokens::WOLF, Subtype::Forest)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], howl), ..oracle::HOWL_OF_THE_NIGHT_PACK };

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
