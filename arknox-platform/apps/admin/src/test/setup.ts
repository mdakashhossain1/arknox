import { configure } from '@testing-library/react'

// The first render of a screen loads its lazy code, which can take seconds on a busy machine.
configure({ asyncUtilTimeout: 10_000 })
