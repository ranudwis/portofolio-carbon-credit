import type { IconName } from '@/icons'

export type ModuleName =
  'projects' | 'data' | 'reports' | 'accounts' | 'transactions' | 'members' | 'settings'

export interface ModulePage {
  name: ModuleName
  routeName: string
  path: string
  label: string
  group: NavigationGroupName
  icon: IconName
  summary: string
  placeholder: string
}

export type NavigationGroupName = 'Register' | 'Credits' | 'Administration'

export interface NavigationGroup {
  label: NavigationGroupName
  items: ModulePage[]
}

export const modulePages: ModulePage[] = [
  {
    name: 'projects',
    routeName: 'projects',
    path: 'projects',
    label: 'Projects',
    group: 'Register',
    icon: 'projects',
    summary: 'Projects and their GPS-defined components.',
    placeholder:
      'Projects, their component polygons and account links will be managed here once the registry feature is defined.',
  },
  {
    name: 'data',
    routeName: 'data',
    path: 'data',
    label: 'Data',
    group: 'Register',
    icon: 'data',
    summary: 'Datasets, uploaded files and measurement history.',
    placeholder:
      'Dataset uploads, file versions and effective-dated measurements will be reviewed here once the data feature is defined.',
  },
  {
    name: 'reports',
    routeName: 'reports',
    path: 'reports',
    label: 'Reports',
    group: 'Register',
    icon: 'reports',
    summary: 'Period reports, algorithms and credit issuance.',
    placeholder:
      'Report runs, algorithm versions and month-over-month issuance will be reviewed here once the reporting feature is defined.',
  },
  {
    name: 'accounts',
    routeName: 'accounts',
    path: 'accounts',
    label: 'Accounts',
    group: 'Credits',
    icon: 'accounts',
    summary: 'Holding and retired accounts and project-component links.',
    placeholder:
      'Holding and retired balances, and their project-component links, will be listed here once the credits feature is defined.',
  },
  {
    name: 'transactions',
    routeName: 'transactions',
    path: 'transactions',
    label: 'Transactions',
    group: 'Credits',
    icon: 'transactions',
    summary: 'Double-entry transfers and retirements.',
    placeholder:
      'Debit and credit entries for transfers and retirements will be listed here once the transactions feature is defined.',
  },
  {
    name: 'members',
    routeName: 'members',
    path: 'members',
    label: 'Members',
    group: 'Administration',
    icon: 'members',
    summary: 'Users, groups and permission roles.',
    placeholder:
      'Tenant users, groups and role assignments will be managed here once the access feature is defined.',
  },
  {
    name: 'settings',
    routeName: 'settings',
    path: 'settings',
    label: 'Settings',
    group: 'Administration',
    icon: 'settings',
    summary: 'Tenant profile and carbon categories.',
    placeholder:
      'Tenant details and carbon category configuration will live here once the settings feature is defined.',
  },
]

export const navigationGroups: NavigationGroup[] = (
  ['Register', 'Credits', 'Administration'] as NavigationGroupName[]
).map((label) => ({
  label,
  items: modulePages.filter((page) => page.group === label),
}))

export const overviewLink = {
  routeName: 'portfolio',
  label: 'Overview',
  icon: 'overview' as IconName,
}
