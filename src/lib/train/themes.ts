import { t } from '../language/language.svelte';
/** The names are the ones Lichess uses. Rust knows the same list. */
export const THEMES: { group: string; themes: Record<string, string> }[] = [
  {
    group: 'Checkmate',
    themes: {
      mateIn1: 'Mate in 1',
      mateIn2: 'Mate in 2',
      mateIn3: 'Mate in 3',
      mateIn4: 'Mate in 4',
      mateIn5: 'Mate in 5 or more',
      backRankMate: 'Back rank mate',
      smotheredMate: 'Smothered mate',
    },
  },
  {
    group: 'Winning material',
    themes: {
      fork: 'Fork',
      pin: 'Pin',
      skewer: 'Skewer',
      discoveredAttack: 'Discovered attack',
      discoveredCheck: 'Discovered check',
      doubleCheck: 'Double check',
      hangingPiece: 'Hanging piece',
      trappedPiece: 'Trapped piece',
      capturingDefender: 'Capture the defender',
      xRayAttack: 'X-ray attack',
    },
  },
  {
    group: 'Ideas',
    themes: {
      sacrifice: 'Sacrifice',
      deflection: 'Deflection',
      attraction: 'Attraction',
      clearance: 'Clearance',
      interference: 'Interference',
      intermezzo: 'In-between move',
      quietMove: 'Quiet move',
      defensiveMove: 'Defence',
      zugzwang: 'Zugzwang',
    },
  },
  {
    group: 'Attack',
    themes: {
      exposedKing: 'Exposed king',
      kingsideAttack: 'Kingside attack',
      queensideAttack: 'Queenside attack',
      attackingF2F7: 'Attack on f2 or f7',
    },
  },
  {
    group: 'Pawns and special moves',
    themes: {
      advancedPawn: 'Advanced pawn',
      promotion: 'Promotion',
      underPromotion: 'Underpromotion',
      enPassant: 'En passant',
      castling: 'Castling',
    },
  },
  {
    group: 'Part of the game',
    themes: {
      opening: 'Opening',
      middlegame: 'Middlegame',
      endgame: 'Endgame',
      pawnEndgame: 'Pawn endgame',
      knightEndgame: 'Knight endgame',
      bishopEndgame: 'Bishop endgame',
      rookEndgame: 'Rook endgame',
      queenEndgame: 'Queen endgame',
      queenRookEndgame: 'Queen and rook endgame',
    },
  },
];

const NAMES = new Map(THEMES.flatMap(({ themes }) => Object.entries(themes)));

/** Translated. Themes without a name here say little, such as `mate`. */
export const themeNames = (themes: string[]) =>
  themes.flatMap((theme) => {
    const name = NAMES.get(theme);
    return name ? t(name) : [];
  });
