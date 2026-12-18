import { definePreset } from '@openvue/themes'
import Aura from '@openvue/themes/aura'

export const ClearingPreset = definePreset(Aura, {
  primitive: {
    borderRadius: {
      none: '0',
      xs: '2px',
      sm: '2px',
      md: '2px',
      lg: '3px',
      xl: '4px',
    },
  },
  semantic: {
    primary: {
      50: '#eef4e4',
      100: '#dbe9d0',
      200: '#bdd4b4',
      300: '#91b29a',
      400: '#5b8971',
      500: '#0b3a2d',
      600: '#072a21',
      700: '#052118',
      800: '#041a13',
      900: '#03130e',
      950: '#020c09',
    },
    focusRing: {
      width: '2px',
      style: 'solid',
      color: '{primary.color}',
      offset: '2px',
      shadow: 'none',
    },
    formField: {
      borderRadius: '2px',
    },
    content: {
      borderRadius: '2px',
    },
    overlay: {
      select: {
        borderRadius: '2px',
        shadow: '0 16px 32px -24px rgba(7, 42, 33, 0.55)',
      },
      popover: {
        borderRadius: '2px',
        padding: '0.75rem',
        shadow: '0 18px 36px -24px rgba(7, 42, 33, 0.6)',
      },
      modal: {
        borderRadius: '2px',
        padding: '1.25rem',
        shadow: '0 24px 48px -30px rgba(7, 42, 33, 0.7)',
      },
      navigation: {
        shadow: '0 18px 36px -24px rgba(7, 42, 33, 0.6)',
      },
    },
    colorScheme: {
      light: {
        surface: {
          0: '#fafbf6',
          50: '#f2f4ec',
          100: '#e7ebdf',
          200: '#d6dccb',
          300: '#bcc6b6',
          400: '#94a39a',
          500: '#63756b',
          600: '#3e5047',
          700: '#243129',
          800: '#111d17',
          900: '#0b1712',
          950: '#07100c',
        },
        primary: {
          color: '#0b3a2d',
          contrastColor: '#eef4e4',
          hoverColor: '#072a21',
          activeColor: '#072a21',
        },
        highlight: {
          background: 'rgba(216, 242, 92, 0.35)',
          focusBackground: 'rgba(216, 242, 92, 0.5)',
          color: '#072a21',
          focusColor: '#072a21',
        },
        mask: {
          background: 'rgba(7, 42, 33, 0.58)',
          color: '#f2f4ec',
        },
        formField: {
          background: '#fafbf6',
          disabledBackground: '#e7ebdf',
          filledBackground: '#e7ebdf',
          filledHoverBackground: '#e7ebdf',
          filledFocusBackground: '#fafbf6',
          borderColor: 'rgba(17, 29, 23, 0.24)',
          hoverBorderColor: 'rgba(17, 29, 23, 0.42)',
          focusBorderColor: '#0b3a2d',
          invalidBorderColor: '#b53822',
          color: '#111d17',
          disabledColor: '#63756b',
          placeholderColor: '#63756b',
          invalidPlaceholderColor: '#8f2a19',
          floatLabelColor: '#3e5047',
          floatLabelFocusColor: '#0b3a2d',
          floatLabelActiveColor: '#3e5047',
          floatLabelInvalidColor: '#b53822',
          iconColor: '#3e5047',
          shadow: 'none',
        },
        text: {
          color: '#111d17',
          hoverColor: '#072a21',
          mutedColor: '#3e5047',
          hoverMutedColor: '#111d17',
        },
        content: {
          background: '#fafbf6',
          hoverBackground: '#e7ebdf',
          borderColor: 'rgba(17, 29, 23, 0.16)',
          color: '#111d17',
          hoverColor: '#072a21',
        },
        overlay: {
          select: {
            background: '#fafbf6',
            borderColor: 'rgba(17, 29, 23, 0.24)',
            color: '#111d17',
          },
          popover: {
            background: '#fafbf6',
            borderColor: 'rgba(17, 29, 23, 0.24)',
            color: '#111d17',
          },
          modal: {
            background: '#f2f4ec',
            borderColor: 'rgba(17, 29, 23, 0.24)',
            color: '#111d17',
          },
        },
        list: {
          option: {
            focusBackground: '#e7ebdf',
            selectedBackground: 'rgba(216, 242, 92, 0.35)',
            selectedFocusBackground: 'rgba(216, 242, 92, 0.5)',
            color: '#111d17',
            focusColor: '#072a21',
            selectedColor: '#072a21',
            selectedFocusColor: '#072a21',
            icon: {
              color: '#3e5047',
              focusColor: '#0b3a2d',
            },
          },
          optionGroup: {
            background: 'transparent',
            color: '#3e5047',
          },
        },
        navigation: {
          item: {
            focusBackground: '#e7ebdf',
            activeBackground: '#e7ebdf',
            color: '#111d17',
            focusColor: '#072a21',
            activeColor: '#072a21',
            icon: {
              color: '#3e5047',
              focusColor: '#0b3a2d',
              activeColor: '#0b3a2d',
            },
          },
          submenuLabel: {
            background: 'transparent',
            color: '#3e5047',
          },
          submenuIcon: {
            color: '#3e5047',
            focusColor: '#0b3a2d',
            activeColor: '#0b3a2d',
          },
        },
      },
    },
  },
  components: {
    button: {
      borderRadius: '2px',
      label: {
        fontWeight: '600',
      },
    },
    card: {
      root: {
        background: '{content.background}',
        borderRadius: '2px',
        color: '{content.color}',
        shadow: 'none',
      },
    },
    avatar: {
      root: {
        width: '2rem',
        height: '2rem',
        fontSize: '0.75rem',
        background: '{primary.color}',
        color: '{primary.contrast.color}',
        borderRadius: '2px',
      },
    },
    breadcrumb: {
      root: {
        padding: '0',
        background: 'transparent',
        gap: '0.4rem',
      },
      item: {
        color: '{text.muted.color}',
        hoverColor: '{text.color}',
        borderRadius: '2px',
        gap: '0.25rem',
        icon: {
          color: '{text.muted.color}',
          hoverColor: '{primary.color}',
        },
        focusRing: {
          width: '{focus.ring.width}',
          style: '{focus.ring.style}',
          color: '{focus.ring.color}',
          offset: '{focus.ring.offset}',
          shadow: '{focus.ring.shadow}',
        },
      },
      separator: {
        color: '{text.muted.color}',
      },
    },
    tag: {
      fontSize: '0.6875rem',
      fontWeight: '600',
      padding: '0.25rem 0.5rem',
      gap: '0.25rem',
      borderRadius: '2px',
    },
    drawer: {
      root: {
        background: '#0b3a2d',
        borderColor: 'transparent',
        color: '#eef4e4',
        shadow: '0 24px 48px -24px rgba(4, 19, 15, 0.72)',
      },
      header: {
        padding: '1.25rem',
      },
      content: {
        padding: '0',
      },
    },
    menu: {
      root: {
        background: '#fafbf6',
        borderColor: 'rgba(17, 29, 23, 0.24)',
        color: '#111d17',
        borderRadius: '2px',
        shadow: '0 18px 36px -24px rgba(7, 42, 33, 0.6)',
      },
      list: {
        padding: '0.35rem',
        gap: '2px',
      },
      item: {
        padding: '0.6rem 0.75rem',
        borderRadius: '2px',
        gap: '0.5rem',
        focusBackground: '#e7ebdf',
        color: '#111d17',
        focusColor: '#072a21',
      },
    },
  },
})
